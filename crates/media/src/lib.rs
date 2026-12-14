#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_MAX_VIDEO_SIZE_BYTES: u64 = 2_147_483_648;
pub const DEFAULT_MAX_AUDIO_SIZE_BYTES: u64 = 1_073_741_824;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoMetadata {
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub codec: String,
    pub pixel_format: Option<String>,
    pub has_audio: bool,
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioMetadata {
    pub duration_seconds: f64,
    pub sample_rate: u32,
    pub channels: u16,
    pub codec: String,
    pub bit_rate: Option<u64>,
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaToolsStatus {
    pub ffmpeg_available: bool,
    pub ffprobe_available: bool,
    pub ffmpeg_version: Option<String>,
    pub ffprobe_version: Option<String>,
    pub ffmpeg_path: String,
    pub ffprobe_path: String,
    pub diagnostic_message: Option<String>,
}

#[async_trait]
pub trait MediaInspector: Send + Sync {
    async fn inspect_video(&self, file_path: &Path) -> DomainResult<VideoMetadata>;
    async fn inspect_audio(&self, file_path: &Path) -> DomainResult<AudioMetadata>;
    async fn check_tools(&self) -> DomainResult<MediaToolsStatus>;
}

pub fn validate_camera_filename(path: &Path) -> DomainResult<(String, &'static str, &'static str)> {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .ok_or_else(|| DomainError::validation("Camera video path must include a valid filename"))?
        .to_string();

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    match ext.as_str() {
        "mp4" => Ok((filename, "mp4", "video/mp4")),
        "mov" => Ok((filename, "mov", "video/quicktime")),
        _ => Err(DomainError::unsupported_media(
            "Camera video must be an MP4 or MOV file",
        )),
    }
}

pub fn validate_master_audio_filename(
    path: &Path,
) -> DomainResult<(String, &'static str, &'static str)> {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .ok_or_else(|| DomainError::validation("Master audio path must include a valid filename"))?
        .to_string();

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    match ext.as_str() {
        "wav" => Ok((filename, "wav", "audio/wav")),
        _ => Err(DomainError::unsupported_media(
            "Master audio must be a WAV file",
        )),
    }
}

pub fn validate_file_size(size_bytes: u64, max_bytes: u64, label: &str) -> DomainResult<()> {
    if size_bytes == 0 {
        return Err(DomainError::unsupported_media(format!(
            "{label} file is empty (0 bytes)"
        )));
    }
    if size_bytes > max_bytes {
        return Err(DomainError::payload_too_large(format!(
            "{label} exceeds maximum allowed size of {max_bytes} bytes"
        )));
    }
    Ok(())
}

/// Validates container header signatures (MP4/MOV ISO BMFF `ftyp` box, WAV `RIFF`..`WAVE`)
/// rather than relying solely on filename extensions.
pub fn validate_media_magic_bytes(header: &[u8], expected_kind: &str) -> DomainResult<()> {
    match expected_kind {
        "mp4" | "mov" => {
            if header.len() >= 8 && &header[4..8] == b"ftyp" {
                Ok(())
            } else {
                Err(DomainError::unsupported_media(
                    "File header is not a valid MP4/MOV ISO BMFF container",
                ))
            }
        }
        "wav" => {
            if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WAVE" {
                Ok(())
            } else {
                Err(DomainError::unsupported_media(
                    "File header is not a valid RIFF/WAVE audio file",
                ))
            }
        }
        _ => Err(DomainError::unsupported_media(
            "Unsupported media container",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn validates_supported_extensions() {
        let (name, ext, mime) =
            validate_camera_filename(&PathBuf::from("/tmp/DJ Set Camera.MP4")).unwrap();
        assert_eq!(name, "DJ Set Camera.MP4");
        assert_eq!(ext, "mp4");
        assert_eq!(mime, "video/mp4");

        let (_, ext2, mime2) = validate_camera_filename(&PathBuf::from("clip.mov")).unwrap();
        assert_eq!(ext2, "mov");
        assert_eq!(mime2, "video/quicktime");

        assert!(validate_camera_filename(&PathBuf::from("clip.mkv")).is_err());
        assert!(validate_master_audio_filename(&PathBuf::from("master.WAV")).is_ok());
        assert!(validate_master_audio_filename(&PathBuf::from("master.mp3")).is_err());
    }

    #[test]
    fn validates_size_and_magic_bytes() {
        assert!(validate_file_size(0, 1024, "Video").is_err());
        assert!(validate_file_size(1025, 1024, "Video").is_err());
        assert!(validate_file_size(1024, 1024, "Video").is_ok());

        let valid_mp4 = b"\x00\x00\x00\x18ftypisom";
        assert!(validate_media_magic_bytes(valid_mp4, "mp4").is_ok());
        assert!(validate_media_magic_bytes(b"not-an-mp4!!", "mp4").is_err());

        let valid_wav = b"RIFF\x24\x00\x00\x00WAVEfmt ";
        assert!(validate_media_magic_bytes(valid_wav, "wav").is_ok());
        assert!(validate_media_magic_bytes(b"RIFF\x00\x00\x00\x00AVI ", "wav").is_err());
    }
}
