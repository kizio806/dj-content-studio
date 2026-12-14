use djcs_domain::DomainResult;
use djcs_process_manager::{discover_executable, os_args, run_captured, ProcessRequest};
use std::path::Path;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

pub async fn generate_synthetic_camera_mp4(dest: &Path, duration_secs: f64) -> DomainResult<()> {
    let ffmpeg = discover_executable(None, "ffmpeg");
    let dur = format!("{duration_secs:.2}");
    let video_src = format!("testsrc=size=640x360:rate=30:duration={dur}");
    let audio_src = format!("sine=frequency=440:sample_rate=44100:duration={dur}");

    run_captured(
        ProcessRequest {
            program: ffmpeg,
            args: os_args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                &video_src,
                "-f",
                "lavfi",
                "-i",
                &audio_src,
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                &dest.to_string_lossy(),
            ]),
            working_dir: None,
            timeout: Duration::from_secs(20),
        },
        CancellationToken::new(),
        None,
    )
    .await?;
    Ok(())
}

pub async fn generate_synthetic_master_wav(dest: &Path, duration_secs: f64) -> DomainResult<()> {
    let ffmpeg = discover_executable(None, "ffmpeg");
    let dur = format!("{duration_secs:.2}");
    let audio_src = format!("sine=frequency=880:sample_rate=48000:duration={dur}");

    run_captured(
        ProcessRequest {
            program: ffmpeg,
            args: os_args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                &audio_src,
                "-ac",
                "2",
                &dest.to_string_lossy(),
            ]),
            working_dir: None,
            timeout: Duration::from_secs(20),
        },
        CancellationToken::new(),
        None,
    )
    .await?;
    Ok(())
}
