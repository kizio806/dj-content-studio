#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult};
use djcs_media::{AudioMetadata, MediaInspector, MediaToolsStatus, VideoMetadata};
use djcs_process_manager::{discover_executable, os_args, run_captured, ProcessRequest};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: String,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    pix_fmt: Option<String>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u16>,
    duration: Option<String>,
    bit_rate: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
    bit_rate: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    streams: Vec<FfprobeStream>,
    format: FfprobeFormat,
}

#[must_use]
pub fn parse_frame_rate(raw: Option<&str>) -> f64 {
    let Some(raw_str) = raw else {
        return 30.0;
    };
    let mut parts = raw_str.split('/');
    let Some(num_str) = parts.next() else {
        return 30.0;
    };
    let Ok(num) = num_str.trim().parse::<f64>() else {
        return 30.0;
    };
    let den = match parts.next() {
        Some(den_str) => match den_str.trim().parse::<f64>() {
            Ok(d) => d,
            Err(_) => return 30.0,
        },
        None => 1.0,
    };
    if !num.is_finite() || !den.is_finite() || den == 0.0 || num <= 0.0 {
        return 30.0;
    }
    ((num / den) * 100.0).round() / 100.0
}

#[derive(Debug, Clone)]
pub struct FfprobeAdapter {
    ffmpeg_custom: Arc<RwLock<Option<String>>>,
    ffprobe_custom: Arc<RwLock<Option<String>>>,
}

impl FfprobeAdapter {
    #[must_use]
    pub fn new(ffmpeg_custom: Option<String>, ffprobe_custom: Option<String>) -> Self {
        Self {
            ffmpeg_custom: Arc::new(RwLock::new(ffmpeg_custom)),
            ffprobe_custom: Arc::new(RwLock::new(ffprobe_custom)),
        }
    }

    pub fn update_custom_paths(
        &self,
        ffmpeg_custom: Option<String>,
        ffprobe_custom: Option<String>,
    ) {
        if let Ok(mut guard) = self.ffmpeg_custom.write() {
            *guard = ffmpeg_custom;
        }
        if let Ok(mut guard) = self.ffprobe_custom.write() {
            *guard = ffprobe_custom;
        }
    }

    #[must_use]
    pub fn resolve_ffprobe_path(&self) -> PathBuf {
        let custom = self.ffprobe_custom.read().ok().and_then(|g| g.clone());
        discover_executable(custom.as_deref(), "ffprobe")
    }

    #[must_use]
    pub fn resolve_ffmpeg_path(&self) -> PathBuf {
        let custom = self.ffmpeg_custom.read().ok().and_then(|g| g.clone());
        discover_executable(custom.as_deref(), "ffmpeg")
    }

    async fn run_ffprobe(&self, file_path: &Path) -> DomainResult<FfprobeOutput> {
        let ffprobe = self.resolve_ffprobe_path();
        let file_os = file_path.as_os_str().to_os_string();
        let mut args = os_args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ]);
        args.push(file_os);

        let output = run_captured(
            ProcessRequest {
                program: ffprobe,
                args,
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .map_err(|err| {
            DomainError::unsupported_media("Failed to inspect media file with ffprobe")
                .with_details(err.message)
        })?;

        serde_json::from_str::<FfprobeOutput>(&output.stdout).map_err(|err| {
            DomainError::unsupported_media(format!(
                "FFprobe returned unexpected metadata format: {err}"
            ))
        })
    }
}

#[async_trait]
impl MediaInspector for FfprobeAdapter {
    async fn inspect_video(&self, file_path: &Path) -> DomainResult<VideoMetadata> {
        let meta = tokio::fs::metadata(file_path)
            .await
            .map_err(|err| DomainError::not_found(format!("Video file unavailable: {err}")))?;
        let probe = self.run_ffprobe(file_path).await?;

        let video_stream = probe
            .streams
            .iter()
            .find(|s| s.codec_type == "video")
            .ok_or_else(|| {
                DomainError::unsupported_media("File does not contain a valid video stream")
            })?;

        let width = video_stream
            .width
            .filter(|w| *w > 0)
            .ok_or_else(|| DomainError::unsupported_media("Video stream width is missing"))?;
        let height = video_stream
            .height
            .filter(|h| *h > 0)
            .ok_or_else(|| DomainError::unsupported_media("Video stream height is missing"))?;

        let has_audio = probe.streams.iter().any(|s| s.codec_type == "audio");
        let duration_raw = probe
            .format
            .duration
            .as_deref()
            .or(video_stream.duration.as_deref())
            .unwrap_or("0");
        let duration_seconds = duration_raw.parse::<f64>().unwrap_or(0.0);
        if !duration_seconds.is_finite() || duration_seconds <= 0.0 {
            return Err(DomainError::unsupported_media(
                "Video duration must be greater than zero",
            ));
        }

        let fps = parse_frame_rate(
            video_stream
                .avg_frame_rate
                .as_deref()
                .or(video_stream.r_frame_rate.as_deref()),
        );

        Ok(VideoMetadata {
            duration_seconds: (duration_seconds * 1000.0).round() / 1000.0,
            width,
            height,
            fps,
            codec: video_stream
                .codec_name
                .clone()
                .unwrap_or_else(|| "unknown".to_string()),
            pixel_format: video_stream.pix_fmt.clone(),
            has_audio,
            file_size_bytes: meta.len(),
        })
    }

    async fn inspect_audio(&self, file_path: &Path) -> DomainResult<AudioMetadata> {
        let meta = tokio::fs::metadata(file_path)
            .await
            .map_err(|err| DomainError::not_found(format!("Audio file unavailable: {err}")))?;
        let probe = self.run_ffprobe(file_path).await?;

        let audio_stream = probe
            .streams
            .iter()
            .find(|s| s.codec_type == "audio")
            .ok_or_else(|| {
                DomainError::unsupported_media("File does not contain a valid audio stream")
            })?;

        let duration_raw = probe
            .format
            .duration
            .as_deref()
            .or(audio_stream.duration.as_deref())
            .unwrap_or("0");
        let duration_seconds = duration_raw.parse::<f64>().unwrap_or(0.0);
        if !duration_seconds.is_finite() || duration_seconds <= 0.0 {
            return Err(DomainError::unsupported_media(
                "Audio duration must be greater than zero",
            ));
        }

        let sample_rate = audio_stream
            .sample_rate
            .as_deref()
            .unwrap_or("0")
            .parse::<u32>()
            .unwrap_or(0);
        if sample_rate == 0 {
            return Err(DomainError::unsupported_media(
                "Audio sample rate is invalid",
            ));
        }

        let channels = audio_stream.channels.unwrap_or(2);
        let bit_rate = audio_stream
            .bit_rate
            .as_deref()
            .or(probe.format.bit_rate.as_deref())
            .and_then(|s| s.parse::<u64>().ok());

        Ok(AudioMetadata {
            duration_seconds: (duration_seconds * 1000.0).round() / 1000.0,
            sample_rate,
            channels,
            codec: audio_stream
                .codec_name
                .clone()
                .unwrap_or_else(|| "unknown".to_string()),
            bit_rate,
            file_size_bytes: meta.len(),
        })
    }

    async fn check_tools(&self) -> DomainResult<MediaToolsStatus> {
        let ffmpeg_path = self.resolve_ffmpeg_path();
        let ffprobe_path = self.resolve_ffprobe_path();

        let ffmpeg_res = run_captured(
            ProcessRequest {
                program: ffmpeg_path.clone(),
                args: os_args(["-version"]),
                working_dir: None,
                timeout: Duration::from_secs(5),
            },
            CancellationToken::new(),
            None,
        )
        .await;

        let ffprobe_res = run_captured(
            ProcessRequest {
                program: ffprobe_path.clone(),
                args: os_args(["-version"]),
                working_dir: None,
                timeout: Duration::from_secs(5),
            },
            CancellationToken::new(),
            None,
        )
        .await;

        let ffmpeg_version = ffmpeg_res
            .as_ref()
            .ok()
            .and_then(|o| o.stdout.lines().next().map(str::to_string));
        let ffprobe_version = ffprobe_res
            .as_ref()
            .ok()
            .and_then(|o| o.stdout.lines().next().map(str::to_string));

        let ffmpeg_available = ffmpeg_res.is_ok();
        let ffprobe_available = ffprobe_res.is_ok();
        let diagnostic_message = match (ffmpeg_available, ffprobe_available) {
            (true, true) => None,
            _ => Some(
                "FFmpeg and FFprobe must both be installed and reachable in PATH or configured in Settings."
                    .to_string(),
            ),
        };

        Ok(MediaToolsStatus {
            ffmpeg_available,
            ffprobe_available,
            ffmpeg_version,
            ffprobe_version,
            ffmpeg_path: ffmpeg_path.display().to_string(),
            ffprobe_path: ffprobe_path.display().to_string(),
            diagnostic_message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn parses_rational_frame_rates() {
        assert!((parse_frame_rate(Some("30000/1001")) - 29.97).abs() < 0.01);
        assert!((parse_frame_rate(Some("30/1")) - 30.0).abs() < f64::EPSILON);
        assert!((parse_frame_rate(Some("0/0")) - 30.0).abs() < f64::EPSILON);
        assert!((parse_frame_rate(None) - 30.0).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn inspects_real_generated_mp4_and_wav_and_rejects_corrupt_files() {
        let tmp = TempDir::new().unwrap();
        let mp4 = tmp.path().join("cam.mp4");
        let wav = tmp.path().join("master.wav");
        let bad = tmp.path().join("corrupt.mp4");

        let ffmpeg = discover_executable(None, "ffmpeg");
        run_captured(
            ProcessRequest {
                program: ffmpeg.clone(),
                args: os_args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=size=320x240:rate=30:duration=1",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:sample_rate=44100:duration=1",
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    mp4.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();

        run_captured(
            ProcessRequest {
                program: ffmpeg,
                args: os_args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=880:sample_rate=48000:duration=1",
                    "-ac",
                    "2",
                    wav.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(15),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();

        tokio::fs::write(&bad, b"not media").await.unwrap();

        let inspector = FfprobeAdapter::new(None, None);
        let tools = inspector.check_tools().await.unwrap();
        assert!(tools.ffmpeg_available && tools.ffprobe_available);

        let vmeta = inspector.inspect_video(&mp4).await.unwrap();
        assert_eq!(vmeta.width, 320);
        assert_eq!(vmeta.height, 240);
        assert!(vmeta.has_audio);
        assert!(vmeta.duration_seconds > 0.5);

        let ameta = inspector.inspect_audio(&wav).await.unwrap();
        assert_eq!(ameta.sample_rate, 48000);
        assert_eq!(ameta.channels, 2);

        assert!(inspector.inspect_video(&bad).await.is_err());
        assert!(inspector.inspect_audio(&bad).await.is_err());

        // Video-only MP4 rejected when inspected as master audio
        let video_only = tmp.path().join("silent.mp4");
        run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args([
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=size=160x120:rate=15:duration=0.5",
                    "-an",
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p",
                    video_only.to_str().unwrap(),
                ]),
                working_dir: None,
                timeout: Duration::from_secs(10),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();
        let silent_meta = inspector.inspect_video(&video_only).await.unwrap();
        assert!(!silent_meta.has_audio);
        assert!(inspector.inspect_audio(&video_only).await.is_err());

        // Missing custom binary reports unavailable diagnostic cleanly
        let broken = FfprobeAdapter::new(
            Some("/nonexistent/custom/ffmpeg".to_string()),
            Some("/nonexistent/custom/ffprobe".to_string()),
        );
        let broken_status = broken.check_tools().await.unwrap();
        assert!(!broken_status.ffmpeg_available);
        assert!(!broken_status.ffprobe_available);
        assert!(broken_status.diagnostic_message.is_some());
    }
}
