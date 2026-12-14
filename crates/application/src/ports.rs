use async_trait::async_trait;
use djcs_contracts::{AppSettingsDto, RenderEventDto};
use djcs_domain::{DomainResult, ProjectId, RenderJobId};
use djcs_rendering::RenderJob;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub struct MediaLimits {
    pub max_video_size_bytes: u64,
    pub max_audio_size_bytes: u64,
    pub max_artwork_size_bytes: u64,
}

impl Default for MediaLimits {
    fn default() -> Self {
        Self {
            max_video_size_bytes: djcs_media::DEFAULT_MAX_VIDEO_SIZE_BYTES,
            max_audio_size_bytes: djcs_media::DEFAULT_MAX_AUDIO_SIZE_BYTES,
            max_artwork_size_bytes: djcs_assets::DEFAULT_MAX_ARTWORK_SIZE_BYTES,
        }
    }
}

/// Port encapsulating managed project filesystem storage with symlink & traversal safety.
#[async_trait]
pub trait ProjectStorage: Send + Sync {
    fn project_dir(&self, project_id: ProjectId) -> DomainResult<PathBuf>;

    fn resolve_project_relative(
        &self,
        project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<PathBuf>;

    /// Reads the leading bytes of an external user file to verify its magic container header.
    async fn read_header_bytes(&self, source_path: &Path, count: usize) -> DomainResult<Vec<u8>>;

    /// Returns file byte size of an external file without loading contents into RAM.
    async fn file_size(&self, source_path: &Path) -> DomainResult<u64>;

    /// Copies an external file cleanly into `projects/<id>/<relative_path>` using an atomic write.
    /// Never modifies `source_path`.
    async fn import_source_file(
        &self,
        project_id: ProjectId,
        source_path: &Path,
        relative_path: &str,
    ) -> DomainResult<PathBuf>;

    /// Copies a validated export file atomically from managed storage to user-selected `dest_path`.
    async fn export_file(&self, source_path: &Path, dest_path: &Path) -> DomainResult<()>;

    /// Creates a scoped temporary directory for an isolated render operation.
    async fn create_render_temp_dir(&self, job_id: RenderJobId) -> DomainResult<PathBuf>;

    /// Safely deletes an operation temporary directory.
    async fn remove_dir_if_exists(&self, dir: &Path) -> DomainResult<()>;

    /// Safely removes a previously stored project-relative file if it exists.
    async fn remove_file_if_exists(
        &self,
        project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<()>;
}

#[async_trait]
pub trait RenderScheduler: Send + Sync {
    async fn enqueue(&self, job: RenderJob) -> DomainResult<()>;
    async fn cancel(&self, job_id: RenderJobId) -> DomainResult<bool>;
    async fn recover_interrupted_jobs(&self) -> DomainResult<usize>;
}

pub trait RenderEventSink: Send + Sync {
    fn emit(&self, event: RenderEventDto);
}

#[async_trait]
pub trait SettingsStore: Send + Sync {
    async fn get_settings(&self) -> DomainResult<AppSettingsDto>;
    async fn save_settings(&self, settings: &AppSettingsDto) -> DomainResult<()>;
}
