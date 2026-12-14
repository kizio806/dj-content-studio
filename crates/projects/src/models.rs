use async_trait::async_trait;
use djcs_domain::{DomainResult, FolderId, ProjectId, ThemeId, Timestamp, TrackSlot};
use djcs_media::{AudioMetadata, VideoMetadata};
use djcs_synchronization::AudioSyncState;
use djcs_templates::TemplateId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Draft,
    MediaImported,
    Synced,
    Rendering,
    Rendered,
    RenderFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraVideoAsset {
    pub original_filename: String,
    pub stored_relative_path: String,
    pub mime_type: String,
    pub file_size_bytes: u64,
    pub imported_at: Timestamp,
    pub metadata: VideoMetadata,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasterAudioAsset {
    pub original_filename: String,
    pub stored_relative_path: String,
    pub mime_type: String,
    pub file_size_bytes: u64,
    pub imported_at: Timestamp,
    pub metadata: AudioMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackMetadata {
    pub slot: TrackSlot,
    pub title: String,
    pub artist: Option<String>,
    pub artwork_relative_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderOutput {
    pub relative_path: String,
    pub rendered_at: Timestamp,
    pub video: VideoMetadata,
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackUpdate {
    pub slot: TrackSlot,
    pub title: String,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub folder_id: Option<FolderId>,
    pub status: ProjectStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub camera_video: Option<CameraVideoAsset>,
    pub master_audio: Option<MasterAudioAsset>,
    pub tracks: Vec<TrackMetadata>,
    pub sync: AudioSyncState,
    pub template_id: TemplateId,
    pub theme_id: ThemeId,
    pub brand_label_override: Option<String>,
    pub latest_render: Option<RenderOutput>,
}

#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn save_project(&self, project: &Project) -> DomainResult<()>;
    async fn find_project_by_id(&self, id: ProjectId) -> DomainResult<Option<Project>>;
    async fn list_projects(&self) -> DomainResult<Vec<Project>>;
    async fn project_name_exists(
        &self,
        name: &str,
        exclude_id: Option<ProjectId>,
    ) -> DomainResult<bool>;

    async fn list_folders(&self) -> DomainResult<Vec<Folder>>;
    async fn find_folder_by_id(&self, id: FolderId) -> DomainResult<Option<Folder>>;
    async fn save_folder(&self, folder: &Folder) -> DomainResult<()>;
    async fn delete_folder(&self, id: FolderId) -> DomainResult<bool>;
    async fn folder_name_exists(
        &self,
        name: &str,
        exclude_id: Option<FolderId>,
    ) -> DomainResult<bool>;
}
