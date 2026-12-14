#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult, ProjectId, RenderJobId, ThemeId, Timestamp};
use djcs_media::VideoMetadata;
use djcs_projects::RenderOutput;
use djcs_templates::TemplateId;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderJobStatus {
    Queued,
    Preparing,
    Processing,
    Validating,
    Completed,
    Failed,
    Cancelled,
    Interrupted,
}

impl RenderJobStatus {
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Preparing | Self::Processing | Self::Validating
        )
    }

    #[must_use]
    pub const fn is_terminal(self) -> bool {
        !self.is_active()
    }

    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        use RenderJobStatus as S;
        match (self, next) {
            (a, b)
                if matches!(
                    (a, b),
                    (S::Queued, S::Queued) | (S::Processing, S::Processing)
                ) =>
            {
                true
            }
            (S::Queued, S::Preparing | S::Failed | S::Cancelled | S::Interrupted) => true,
            (S::Preparing, S::Processing | S::Failed | S::Cancelled | S::Interrupted) => true,
            (S::Processing, S::Validating | S::Failed | S::Cancelled | S::Interrupted) => true,
            (S::Validating, S::Completed | S::Failed | S::Cancelled | S::Interrupted) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderExportSettings {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub video_bitrate: String,
    pub audio_bitrate: String,
    pub audio_sample_rate: u32,
}

impl Default for RenderExportSettings {
    fn default() -> Self {
        Self {
            width: 1080,
            height: 1920,
            fps: 30,
            video_bitrate: "8M".to_string(),
            audio_bitrate: "192k".to_string(),
            audio_sample_rate: 48_000,
        }
    }
}

impl RenderExportSettings {
    pub fn validate(&self) -> DomainResult<()> {
        if self.width == 0 || self.height == 0 || self.width % 2 != 0 || self.height % 2 != 0 {
            return Err(DomainError::validation(
                "Output dimensions must be positive even integers",
            ));
        }
        if self.fps == 0 || self.fps > 120 {
            return Err(DomainError::validation(
                "Output FPS must be between 1 and 120",
            ));
        }
        if !is_valid_bitrate(&self.video_bitrate) || !is_valid_bitrate(&self.audio_bitrate) {
            return Err(DomainError::validation(
                "Bitrates must be numeric values optionally ending in k/K/m/M",
            ));
        }
        if self.audio_sample_rate != 44_100 && self.audio_sample_rate != 48_000 {
            return Err(DomainError::validation(
                "Audio sample rate must be 44100 or 48000 Hz",
            ));
        }
        Ok(())
    }
}

fn is_valid_bitrate(raw: &str) -> bool {
    let bytes = raw.trim().as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let last = bytes[bytes.len() - 1];
    let digits = if matches!(last, b'k' | b'K' | b'm' | b'M') {
        &bytes[..bytes.len() - 1]
    } else {
        bytes
    };
    !digits.is_empty() && digits.iter().all(u8::is_ascii_digit)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderJob {
    pub id: RenderJobId,
    pub project_id: ProjectId,
    pub status: RenderJobStatus,
    pub progress_percent: u8,
    pub stage: String,
    pub template_id: TemplateId,
    pub theme_id: ThemeId,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub error_message: Option<String>,
    pub output: Option<RenderOutput>,
}

impl RenderJob {
    #[must_use]
    pub fn new_queued(
        project_id: ProjectId,
        template_id: TemplateId,
        theme_id: ThemeId,
        now: Timestamp,
    ) -> Self {
        Self {
            id: RenderJobId::new(),
            project_id,
            status: RenderJobStatus::Queued,
            progress_percent: 0,
            stage: "queued".to_string(),
            template_id,
            theme_id,
            created_at: now,
            updated_at: now,
            error_message: None,
            output: None,
        }
    }

    pub fn transition(
        &mut self,
        next: RenderJobStatus,
        stage: impl Into<String>,
        progress_percent: u8,
        error_message: Option<String>,
        output: Option<RenderOutput>,
        now: Timestamp,
    ) -> DomainResult<()> {
        if !self.status.can_transition_to(next) {
            return Err(DomainError::conflict(format!(
                "Invalid render job transition {:?} -> {:?}",
                self.status, next
            )));
        }
        self.status = next;
        self.stage = stage.into();
        self.progress_percent = progress_percent.min(100);
        self.updated_at = now;
        if let Some(err) = error_message {
            self.error_message = Some(err);
        }
        if let Some(out) = output {
            self.output = Some(out);
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RenderTransitionRequest {
    pub camera_video_path: PathBuf,
    pub master_audio_path: PathBuf,
    pub overlay_png_path: PathBuf,
    pub output_mp4_path: PathBuf,
    pub offset_ms: i32,
    pub target_duration_seconds: f64,
    pub export_settings: RenderExportSettings,
}

pub type ProgressCallback = Arc<dyn Fn(u8) + Send + Sync>;

#[async_trait]
pub trait VideoRenderer: Send + Sync {
    async fn render_transition(
        &self,
        request: RenderTransitionRequest,
        cancel_token: CancellationToken,
        on_progress: ProgressCallback,
    ) -> DomainResult<VideoMetadata>;
}

#[async_trait]
pub trait RenderJobRepository: Send + Sync {
    async fn create_job(&self, job: &RenderJob) -> DomainResult<()>;
    async fn update_job(&self, job: &RenderJob) -> DomainResult<()>;
    async fn find_job_by_id(&self, id: RenderJobId) -> DomainResult<Option<RenderJob>>;
    async fn list_jobs_for_project(&self, project_id: ProjectId) -> DomainResult<Vec<RenderJob>>;
    async fn list_active_jobs(&self) -> DomainResult<Vec<RenderJob>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts() -> Timestamp {
        Timestamp::parse_rfc3339("2026-12-11T12:00:00.000Z").unwrap()
    }

    #[test]
    fn enforces_job_state_machine_transitions() {
        let mut job = RenderJob::new_queued(
            ProjectId::new(),
            TemplateId::Transition,
            ThemeId::default(),
            ts(),
        );
        assert!(job.status.is_active());

        // Cannot jump directly from Queued to Completed without Preparing/Processing/Validating
        assert!(job
            .transition(RenderJobStatus::Completed, "done", 100, None, None, ts())
            .is_err());

        job.transition(RenderJobStatus::Preparing, "overlay", 5, None, None, ts())
            .unwrap();
        job.transition(
            RenderJobStatus::Processing,
            "encoding",
            45,
            None,
            None,
            ts(),
        )
        .unwrap();
        job.transition(
            RenderJobStatus::Validating,
            "verifying",
            99,
            None,
            None,
            ts(),
        )
        .unwrap();
        job.transition(
            RenderJobStatus::Completed,
            "completed",
            100,
            None,
            None,
            ts(),
        )
        .unwrap();
        assert!(job.status.is_terminal());

        // Cannot transition out of terminal state
        assert!(job
            .transition(
                RenderJobStatus::Cancelled,
                "cancelled",
                100,
                None,
                None,
                ts()
            )
            .is_err());
    }

    #[test]
    fn validates_export_settings() {
        let settings = RenderExportSettings::default();
        assert!(settings.validate().is_ok());

        let mut odd = settings.clone();
        odd.width = 1081;
        assert!(odd.validate().is_err());

        let mut bad_br = settings;
        bad_br.video_bitrate = "8M; rm -rf /".to_string();
        assert!(bad_br.validate().is_err());
    }
}
