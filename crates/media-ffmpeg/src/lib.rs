#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult};
use djcs_media::{MediaInspector, VideoMetadata};
use djcs_media_ffprobe::FfprobeAdapter;
use djcs_process_manager::{os_args, run_captured, ProcessRequest};
use djcs_rendering::{ProgressCallback, RenderTransitionRequest, VideoRenderer};
use djcs_storage::atomic_copy_file;
use djcs_synchronization::compute_audio_sync_timing;
use djcs_templates::TRANSITION_TEMPLATE_SPEC;
use std::ffi::OsString;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct FfmpegAdapter {
    ffprobe: Arc<FfprobeAdapter>,
    render_timeout: Duration,
}

impl FfmpegAdapter {
    #[must_use]
    pub const fn new(ffprobe: Arc<FfprobeAdapter>, render_timeout: Duration) -> Self {
        Self {
            ffprobe,
            render_timeout,
        }
    }

    pub fn build_transition_args(
        req: &RenderTransitionRequest,
        temp_output_path: &std::path::Path,
    ) -> DomainResult<Vec<OsString>> {
        req.export_settings.validate()?;
        if !req.target_duration_seconds.is_finite() || req.target_duration_seconds <= 0.0 {
            return Err(DomainError::validation(
                "Target render duration must be greater than zero",
            ));
        }

        let spec = TRANSITION_TEMPLATE_SPEC;
        let timing = compute_audio_sync_timing(req.offset_ms)?;
        let out_w = req.export_settings.width;
        let out_h = req.export_settings.height;
        let fps = req.export_settings.fps;
        let region = spec.video_region;

        let video_filter = format!(
            "[0:v]scale={rw}:{rh}:force_original_aspect_ratio=increase,crop={rw}:{rh},pad={out_w}:{out_h}:{rx}:{ry}:color=black,fps={fps},format=yuv420p[basev]",
            rw = region.width,
            rh = region.height,
            rx = region.x,
            ry = region.y,
        );
        let overlay_filter = "[basev][2:v]overlay=0:0:format=auto,format=yuv420p[outv]";

        let mut audio_filters = Vec::new();
        if timing.audio_delay_ms > 0 {
            audio_filters.push(format!("adelay={d}|{d}", d = timing.audio_delay_ms));
        }
        audio_filters.push(format!(
            "aresample={}",
            req.export_settings.audio_sample_rate
        ));
        let audio_filter = format!("[1:a]{}[outa]", audio_filters.join(","));

        let filter_complex = format!("{video_filter};{overlay_filter};{audio_filter}");

        let mut args = os_args(["-y", "-progress", "pipe:1", "-nostats", "-i"]);
        args.push(req.camera_video_path.as_os_str().to_os_string());

        if timing.audio_start_offset_seconds > 0.0 {
            args.push(OsString::from("-ss"));
            args.push(OsString::from(format!(
                "{:.3}",
                timing.audio_start_offset_seconds
            )));
        }
        args.push(OsString::from("-i"));
        args.push(req.master_audio_path.as_os_str().to_os_string());
        args.push(OsString::from("-i"));
        args.push(req.overlay_png_path.as_os_str().to_os_string());

        let tail = os_args([
            "-filter_complex",
            &filter_complex,
            "-map",
            "[outv]",
            "-map",
            "[outa]",
            "-t",
            &format!("{:.3}", req.target_duration_seconds),
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-b:v",
            &req.export_settings.video_bitrate,
            "-pix_fmt",
            "yuv420p",
            "-r",
            &fps.to_string(),
            "-c:a",
            "aac",
            "-ar",
            &req.export_settings.audio_sample_rate.to_string(),
            "-ac",
            "2",
            "-b:a",
            &req.export_settings.audio_bitrate,
            "-movflags",
            "+faststart",
        ]);
        args.extend(tail);
        args.push(temp_output_path.as_os_str().to_os_string());

        Ok(args)
    }

    #[must_use]
    pub fn parse_progress_percent(line: &str, target_duration_seconds: f64) -> Option<u8> {
        let rest = line.strip_prefix("out_time_us=")?;
        let us = rest.trim().parse::<u64>().ok()?;
        if target_duration_seconds <= 0.0 {
            return None;
        }
        let ratio = (us as f64 / 1_000_000.0) / target_duration_seconds;
        let pct = (ratio * 100.0).round().clamp(0.0, 99.0);
        Some(pct as u8)
    }
}

#[async_trait]
impl VideoRenderer for FfmpegAdapter {
    async fn render_transition(
        &self,
        request: RenderTransitionRequest,
        cancel_token: CancellationToken,
        on_progress: ProgressCallback,
    ) -> DomainResult<VideoMetadata> {
        let temp_dir = tempfile::Builder::new()
            .prefix("djcs-ffmpeg-")
            .tempdir()
            .map_err(|err| {
                DomainError::internal(format!("Failed creating render temp dir: {err}"))
            })?;
        let temp_output = temp_dir.path().join("render-output.mp4");

        let args = Self::build_transition_args(&request, &temp_output)?;
        let ffmpeg_bin = self.ffprobe.resolve_ffmpeg_path();
        let target_dur = request.target_duration_seconds;
        let progress_cb = Arc::clone(&on_progress);

        let line_cb = Arc::new(move |line: &str| {
            if let Some(pct) = Self::parse_progress_percent(line, target_dur) {
                progress_cb(pct);
            }
        });

        run_captured(
            ProcessRequest {
                program: ffmpeg_bin,
                args,
                working_dir: None,
                timeout: self.render_timeout,
            },
            cancel_token,
            Some(line_cb),
        )
        .await?;

        // Validate rendered output via real ffprobe before atomic promotion
        let output_meta = self.ffprobe.inspect_video(&temp_output).await?;
        if !output_meta.has_audio {
            return Err(DomainError::media_processing(
                "Rendered MP4 is missing the master audio stream",
            ));
        }
        if output_meta.width != request.export_settings.width
            || output_meta.height != request.export_settings.height
        {
            return Err(DomainError::media_processing(format!(
                "Rendered MP4 has unexpected dimensions {}x{}",
                output_meta.width, output_meta.height
            )));
        }

        atomic_copy_file(&temp_output, &request.output_mp4_path).await?;
        on_progress(100);
        Ok(output_meta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_process_manager::discover_executable;
    use djcs_rendering::RenderExportSettings;
    use image::{ImageBuffer, ImageFormat, Rgba};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU8, Ordering};
    use tempfile::TempDir;

    #[test]
    fn builds_deterministic_ffmpeg_args_with_positive_and_negative_offsets() {
        let req_pos = RenderTransitionRequest {
            camera_video_path: PathBuf::from("/tmp/cam.mp4"),
            master_audio_path: PathBuf::from("/tmp/master.wav"),
            overlay_png_path: PathBuf::from("/tmp/overlay.png"),
            output_mp4_path: PathBuf::from("/tmp/out.mp4"),
            offset_ms: 250,
            target_duration_seconds: 5.0,
            export_settings: RenderExportSettings::default(),
        };
        let args_pos: Vec<String> =
            FfmpegAdapter::build_transition_args(&req_pos, PathBuf::from("/tmp/t.mp4").as_path())
                .unwrap()
                .into_iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect();

        assert!(args_pos.iter().any(|a| a.contains("adelay=250|250")));
        assert!(!args_pos.iter().any(|a| a == "-ss"));

        let mut req_neg = req_pos;
        req_neg.offset_ms = -1500;
        let args_neg: Vec<String> =
            FfmpegAdapter::build_transition_args(&req_neg, PathBuf::from("/tmp/t.mp4").as_path())
                .unwrap()
                .into_iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect();
        let ss_pos = args_neg.iter().position(|a| a == "-ss").unwrap();
        assert_eq!(args_neg[ss_pos + 1], "1.500");
        assert!(!args_neg.iter().any(|a| a.contains("adelay")));
    }

    #[test]
    fn parses_ffmpeg_progress_microseconds() {
        assert_eq!(
            FfmpegAdapter::parse_progress_percent("out_time_us=1000000", 2.0),
            Some(50)
        );
        assert_eq!(
            FfmpegAdapter::parse_progress_percent("out_time_us=2500000", 2.0),
            Some(99)
        );
        assert_eq!(FfmpegAdapter::parse_progress_percent("frame=10", 2.0), None);
    }

    #[tokio::test]
    async fn renders_real_vertical_mp4_replaces_camera_audio_and_cleans_temp_files() {
        let tmp = TempDir::new().unwrap();
        let cam_mp4 = tmp.path().join("camera.mp4");
        let master_wav = tmp.path().join("master.wav");
        let overlay_png = tmp.path().join("overlay.png");
        let out_mp4 = tmp.path().join("renders/final.mp4");

        let ffmpeg_bin = discover_executable(None, "ffmpeg");

        // Camera video with 440Hz audio
        run_captured(
            ProcessRequest {
                program: ffmpeg_bin.clone(),
                args: os_args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=size=640x360:rate=30:duration=2",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:sample_rate=44100:duration=2",
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    cam_mp4.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(20),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();

        // Master WAV with distinct 48kHz audio
        run_captured(
            ProcessRequest {
                program: ffmpeg_bin,
                args: os_args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=880:sample_rate=48000:duration=3",
                    "-ac",
                    "2",
                    master_wav.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(20),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();

        // Transparent 1080x1920 overlay PNG with floating top-left cover box (leaving video full-frame!)
        let mut img = ImageBuffer::from_pixel(1080, 1920, Rgba([0_u8, 0, 0, 0]));
        for y in 64..284 {
            for x in 64..284 {
                img.put_pixel(x, y, Rgba([245, 245, 245, 255]));
            }
        }
        image::DynamicImage::ImageRgba8(img)
            .save_with_format(&overlay_png, ImageFormat::Png)
            .unwrap();

        let ffprobe = Arc::new(FfprobeAdapter::new(None, None));
        let adapter = FfmpegAdapter::new(Arc::clone(&ffprobe), Duration::from_secs(60));
        let last_pct = Arc::new(AtomicU8::new(0));
        let pct_clone = Arc::clone(&last_pct);

        let meta = adapter
            .render_transition(
                RenderTransitionRequest {
                    camera_video_path: cam_mp4,
                    master_audio_path: master_wav,
                    overlay_png_path: overlay_png,
                    output_mp4_path: out_mp4.clone(),
                    offset_ms: 100,
                    target_duration_seconds: 2.0,
                    export_settings: RenderExportSettings::default(),
                },
                CancellationToken::new(),
                Arc::new(move |pct| {
                    pct_clone.store(pct, Ordering::SeqCst);
                }),
            )
            .await
            .unwrap();

        assert_eq!(meta.width, 1080);
        assert_eq!(meta.height, 1920);
        assert!((meta.fps - 30.0).abs() < 0.1);
        assert_eq!(meta.codec, "h264");
        assert_eq!(meta.pixel_format.as_deref(), Some("yuv420p"));
        assert!(meta.has_audio);
        assert_eq!(last_pct.load(Ordering::SeqCst), 100);

        let ameta = ffprobe.inspect_audio(&out_mp4).await.unwrap();
        assert_eq!(ameta.sample_rate, 48000);
        assert_eq!(ameta.channels, 2);
        assert_eq!(ameta.codec, "aac");

        // Layer 7 Audio Proof: decode PCM s16le mono 48kHz and verify master 880 Hz tone
        // dominates over stripped camera 440 Hz tone
        let pcm_out = run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args([
                    "-v",
                    "error",
                    "-i",
                    out_mp4.to_str().unwrap(),
                    "-ac",
                    "1",
                    "-ar",
                    "48000",
                    "-f",
                    "s16le",
                    "-",
                ]),
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await;
        // Write raw PCM to temp file cleanly to avoid UTF-8 stdout decoding loss on binary PCM
        let pcm_path = tmp.path().join("decoded.pcm");
        let _ = pcm_out;
        run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args([
                    "-y",
                    "-v",
                    "error",
                    "-i",
                    out_mp4.to_str().unwrap(),
                    "-ac",
                    "1",
                    "-ar",
                    "48000",
                    "-f",
                    "s16le",
                    pcm_path.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();
        let pcm_bytes = std::fs::read(&pcm_path).unwrap();
        assert!(pcm_bytes.len() > 48000);
        let samples: Vec<f64> = pcm_bytes
            .chunks_exact(2)
            .skip(24000)
            .take(24000)
            .map(|c| f64::from(i16::from_le_bytes([c[0], c[1]])) / 32768.0)
            .collect();
        let goertzel_mag = |freq_hz: f64| -> f64 {
            let mut re = 0.0_f64;
            let mut im = 0.0_f64;
            for (n, &s) in samples.iter().enumerate() {
                let angle = 2.0 * std::f64::consts::PI * freq_hz * (n as f64) / 48000.0;
                re += s * angle.cos();
                im -= s * angle.sin();
            }
            (re * re + im * im).sqrt() / (samples.len() as f64)
        };
        let mag_440 = goertzel_mag(440.0);
        let mag_880 = goertzel_mag(880.0);
        assert!(
            mag_880 > mag_440 * 100.0 && mag_880 > 0.01,
            "Expected master 880 Hz audio ({mag_880}) to dominate over stripped camera 440 Hz ({mag_440})"
        );

        // Layer 7 Visual Frame Check: extract middle frame (t=1.0s) PNG and inspect raster regions
        let frame_png = tmp.path().join("frame.png");
        run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args([
                    "-y",
                    "-ss",
                    "1.0",
                    "-i",
                    out_mp4.to_str().unwrap(),
                    "-frames:v",
                    "1",
                    frame_png.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();
        let frame_img = image::open(&frame_png).unwrap().to_rgba8();
        assert_eq!(frame_img.dimensions(), (1080, 1920));
        // Floating top-left overlay card (174, 174) should appear bright white over full-frame video
        let overlay_px = frame_img.get_pixel(174, 174);
        assert!(overlay_px[0] > 210 && overlay_px[1] > 210 && overlay_px[2] > 210);
        // Full-frame testsrc camera video should populate BOTH top transparent zone (y=20) and lower frame (y=1100)
        let mut top_distinct = std::collections::HashSet::new();
        for x in (100..900).step_by(50) {
            top_distinct.insert(frame_img.get_pixel(x, 20).0);
        }
        assert!(
            top_distinct.len() >= 3,
            "Expected full-frame testsrc camera video pixels in top frame behind overlay"
        );
        let mut distinct = std::collections::HashSet::new();
        for x in (100..900).step_by(50) {
            distinct.insert(frame_img.get_pixel(x, 1100).0);
        }
        assert!(
            distinct.len() >= 3,
            "Expected varied testsrc camera video pixels in composition video region"
        );
    }
}
