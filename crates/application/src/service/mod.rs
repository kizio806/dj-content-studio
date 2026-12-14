mod media;
mod projects;
mod rendering;
mod system;
mod tracks_and_templates;

use crate::ports::{MediaLimits, ProjectStorage, RenderScheduler, SettingsStore};
use djcs_assets::ImageProcessor;
use djcs_domain::{DomainError, DomainResult, ProjectId};
use djcs_media::MediaInspector;
use djcs_projects::{Project, ProjectRepository};
use djcs_rendering::RenderJobRepository;
use djcs_templates::ThemeRepository;
use std::sync::Arc;

pub struct ApplicationService {
    pub project_repo: Arc<dyn ProjectRepository>,
    pub render_job_repo: Arc<dyn RenderJobRepository>,
    pub storage: Arc<dyn ProjectStorage>,
    pub media_inspector: Arc<dyn MediaInspector>,
    pub image_processor: Arc<dyn ImageProcessor>,
    pub theme_repo: Arc<dyn ThemeRepository>,
    pub render_scheduler: Arc<dyn RenderScheduler>,
    pub settings_store: Arc<dyn SettingsStore>,
    pub limits: MediaLimits,
}

impl std::fmt::Debug for ApplicationService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApplicationService")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl ApplicationService {
    pub(crate) async fn load_project_or_err(&self, id: ProjectId) -> DomainResult<Project> {
        self.project_repo
            .find_project_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Project not found"))
    }
}
