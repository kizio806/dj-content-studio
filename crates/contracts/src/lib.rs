#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use djcs_domain::DomainError;
use serde::{Deserialize, Serialize};
use specta::{Type, Types};
use specta_typescript::{Number, Typescript};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCodeDto {
    ValidationError,
    NotFound,
    Conflict,
    PayloadTooLarge,
    UnsupportedMedia,
    MediaProcessingError,
    PathTraversalError,
    Cancelled,
    InternalError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommandErrorDto {
    pub code: ErrorCodeDto,
    pub message: String,
    pub details: Option<String>,
    pub recoverable: bool,
}

impl From<DomainError> for CommandErrorDto {
    fn from(err: DomainError) -> Self {
        use djcs_domain::DomainErrorCode as C;
        let code = match err.code {
            C::ValidationError => ErrorCodeDto::ValidationError,
            C::NotFound => ErrorCodeDto::NotFound,
            C::Conflict => ErrorCodeDto::Conflict,
            C::PayloadTooLarge => ErrorCodeDto::PayloadTooLarge,
            C::UnsupportedMedia => ErrorCodeDto::UnsupportedMedia,
            C::MediaProcessingError => ErrorCodeDto::MediaProcessingError,
            C::PathTraversalError => ErrorCodeDto::PathTraversalError,
            C::Cancelled => ErrorCodeDto::Cancelled,
            C::InternalError => ErrorCodeDto::InternalError,
        };
        Self {
            code,
            message: err.message,
            details: err.details,
            recoverable: err.recoverable,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatusDto {
    Draft,
    MediaImported,
    Synced,
    Rendering,
    Rendered,
    RenderFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SyncModeDto {
    Manual,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TemplateIdDto {
    Transition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum RenderJobStatusDto {
    Queued,
    Preparing,
    Processing,
    Validating,
    Completed,
    Failed,
    Cancelled,
    Interrupted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MediaKindDto {
    Camera,
    MasterAudio,
    Render,
    Artwork1,
    Artwork2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VideoMetadataDto {
    #[specta(type = Number)]
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    #[specta(type = Number)]
    pub fps: f64,
    pub codec: String,
    pub pixel_format: Option<String>,
    pub has_audio: bool,
    #[specta(type = Number)]
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioMetadataDto {
    #[specta(type = Number)]
    pub duration_seconds: f64,
    pub sample_rate: u32,
    pub channels: u16,
    pub codec: String,
    #[specta(type = Option<Number>)]
    pub bit_rate: Option<u64>,
    #[specta(type = Number)]
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CameraVideoDto {
    pub original_filename: String,
    pub stored_relative_path: String,
    pub mime_type: String,
    #[specta(type = Number)]
    pub file_size_bytes: u64,
    pub imported_at: String,
    pub metadata: VideoMetadataDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MasterAudioDto {
    pub original_filename: String,
    pub stored_relative_path: String,
    pub mime_type: String,
    #[specta(type = Number)]
    pub file_size_bytes: u64,
    pub imported_at: String,
    pub metadata: AudioMetadataDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackMetadataDto {
    pub slot: u8,
    pub title: String,
    pub artist: Option<String>,
    pub artwork_relative_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioSyncStateDto {
    pub offset_ms: i32,
    pub mode: SyncModeDto,
    #[specta(type = Option<Number>)]
    pub confidence: Option<f64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RenderOutputDto {
    pub relative_path: String,
    pub rendered_at: String,
    pub video: VideoMetadataDto,
    #[specta(type = Number)]
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderDto {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub status: ProjectStatusDto,
    pub created_at: String,
    pub updated_at: String,
    pub camera_video: Option<CameraVideoDto>,
    pub master_audio: Option<MasterAudioDto>,
    pub tracks: Vec<TrackMetadataDto>,
    pub sync: AudioSyncStateDto,
    pub template_id: TemplateIdDto,
    pub theme_id: String,
    pub brand_label_override: Option<String>,
    pub latest_render: Option<RenderOutputDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RenderJobDto {
    pub id: String,
    pub project_id: String,
    pub status: RenderJobStatusDto,
    pub progress_percent: u8,
    pub stage: String,
    pub template_id: TemplateIdDto,
    pub theme_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub error_message: Option<String>,
    pub output: Option<RenderOutputDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemePaletteDto {
    pub background: String,
    pub surface: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent: String,
    pub border: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTypographyDto {
    pub font_family: String,
    pub title_weight: u16,
    pub label_weight: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeConfigDto {
    pub id: String,
    pub name: String,
    pub brand_label: String,
    pub palette: ThemePaletteDto,
    pub typography: ThemeTypographyDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VideoRegionDto {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TemplateSpecDto {
    pub id: TemplateIdDto,
    pub name: String,
    pub description: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub header_height: u32,
    pub video_region: VideoRegionDto,
    pub artwork_size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInputDto {
    pub name: String,
    pub theme_id: String,
    pub template_id: TemplateIdDto,
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TrackInputDto {
    pub slot: u8,
    pub title: String,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTracksInputDto {
    pub tracks: Vec<TrackInputDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTemplateSettingsInputDto {
    pub template_id: Option<TemplateIdDto>,
    pub theme_id: Option<String>,
    pub brand_label_override: Option<String>,
    pub clear_brand_override: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MediaToolsStatusDto {
    pub ffmpeg_available: bool,
    pub ffprobe_available: bool,
    pub ffmpeg_version: Option<String>,
    pub ffprobe_version: Option<String>,
    pub ffmpeg_path: String,
    pub ffprobe_path: String,
    pub diagnostic_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RenderEventDto {
    pub job_id: String,
    pub project_id: String,
    pub status: RenderJobStatusDto,
    pub progress_percent: u8,
    pub stage: String,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub ffmpeg_custom_path: Option<String>,
    pub ffprobe_custom_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppPathsInfoDto {
    pub data_root: String,
    pub themes_dir: String,
    pub database_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RekordboxTrackDto {
    pub track_id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub bpm: Option<String>,
    pub duration_seconds: Option<u32>,
}

/// Generates TypeScript definitions for all wire DTOs directly from the Rust definitions.
pub fn export_typescript_types() -> Result<String, specta_typescript::Error> {
    let types = Types::default()
        .register::<ErrorCodeDto>()
        .register::<CommandErrorDto>()
        .register::<ProjectStatusDto>()
        .register::<SyncModeDto>()
        .register::<TemplateIdDto>()
        .register::<RenderJobStatusDto>()
        .register::<MediaKindDto>()
        .register::<VideoMetadataDto>()
        .register::<AudioMetadataDto>()
        .register::<CameraVideoDto>()
        .register::<MasterAudioDto>()
        .register::<TrackMetadataDto>()
        .register::<AudioSyncStateDto>()
        .register::<RenderOutputDto>()
        .register::<FolderDto>()
        .register::<ProjectDto>()
        .register::<RenderJobDto>()
        .register::<ThemePaletteDto>()
        .register::<ThemeTypographyDto>()
        .register::<ThemeConfigDto>()
        .register::<VideoRegionDto>()
        .register::<TemplateSpecDto>()
        .register::<CreateProjectInputDto>()
        .register::<TrackInputDto>()
        .register::<UpdateTracksInputDto>()
        .register::<UpdateTemplateSettingsInputDto>()
        .register::<MediaToolsStatusDto>()
        .register::<RenderEventDto>()
        .register::<AppSettingsDto>()
        .register::<AppPathsInfoDto>()
        .register::<RekordboxTrackDto>();

    Typescript::default()
        .header("// AUTO-GENERATED BY `cargo run -p djcs-contracts --bin export_contracts` — DO NOT EDIT MANUALLY.")
        .export(&types, specta_serde::Format)
}

pub fn write_typescript_contracts(output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let content = export_typescript_types()?;
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output_path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_typescript_contracts_without_bigint_failures() {
        let ts = export_typescript_types().expect("TypeScript generation should succeed");
        assert!(ts.contains("ProjectDto"));
        assert!(ts.contains("RenderJobDto"));
        assert!(ts.contains("ThemeConfigDto"));
        assert!(ts.contains("CommandErrorDto"));
        assert!(ts.contains("RenderEventDto"));
        assert!(!ts.contains("bigint"));
    }

    #[test]
    fn maps_domain_error_to_command_error_dto() {
        let dto =
            CommandErrorDto::from(DomainError::path_traversal("outside root").with_details("p"));
        assert_eq!(dto.code, ErrorCodeDto::PathTraversalError);
        assert_eq!(dto.message, "outside root");
        assert_eq!(dto.details.as_deref(), Some("p"));
        assert!(!dto.recoverable);
    }

    #[test]
    fn generated_typescript_contracts_are_up_to_date() {
        let generated = export_typescript_types().expect("TypeScript generation should succeed");
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../apps/desktop/src/bindings/contracts.generated.ts");
        let committed = std::fs::read_to_string(&path).expect("committed contracts should exist");
        assert_eq!(
            committed.replace("\r\n", "\n"),
            generated.replace("\r\n", "\n"),
            "contracts.generated.ts is stale; run `cargo run -p djcs-contracts --bin export_contracts`"
        );
    }
}
