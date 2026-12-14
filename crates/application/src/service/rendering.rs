use crate::mapper::to_render_job_dto;
use crate::service::ApplicationService;
use djcs_contracts::RenderJobDto;
use djcs_domain::{DomainError, DomainResult, ProjectId, RenderJobId, Timestamp};
use djcs_rendering::{RenderJob, RenderJobStatus};
use std::path::Path;
use tracing::info;

impl ApplicationService {
    pub async fn start_render(&self, project_id_raw: &str) -> DomainResult<RenderJobDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;
        let now = Timestamp::now();
        project.mark_rendering(now)?;

        let mut job = RenderJob::new_queued(
            project.id,
            project.template_id,
            project.theme_id.clone(),
            now,
        );
        self.render_job_repo.create_job(&job).await?;

        if let Err(err) = self.project_repo.save_project(&project).await {
            let _ = job.transition(
                RenderJobStatus::Failed,
                "failed",
                job.progress_percent,
                Some(err.message.clone()),
                None,
                Timestamp::now(),
            );
            let _ = self.render_job_repo.update_job(&job).await;
            return Err(err);
        }

        if let Err(err) = self.render_scheduler.enqueue(job.clone()).await {
            let fail_ts = Timestamp::now();
            let _ = job.transition(
                RenderJobStatus::Failed,
                "failed",
                job.progress_percent,
                Some(err.message.clone()),
                None,
                fail_ts,
            );
            let _ = self.render_job_repo.update_job(&job).await;
            project.restore_after_cancellation_or_interruption(fail_ts);
            let _ = self.project_repo.save_project(&project).await;
            return Err(err);
        }

        info!(project_id = %project_id, job_id = %job.id, "Render job queued");
        Ok(to_render_job_dto(&job))
    }

    pub async fn cancel_render(&self, job_id_raw: &str) -> DomainResult<RenderJobDto> {
        let job_id = RenderJobId::parse(job_id_raw)?;
        let _ = self.render_scheduler.cancel(job_id).await?;
        let job = self
            .render_job_repo
            .find_job_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::not_found("Render job not found"))?;
        Ok(to_render_job_dto(&job))
    }

    pub async fn get_render_job(&self, job_id_raw: &str) -> DomainResult<RenderJobDto> {
        let job_id = RenderJobId::parse(job_id_raw)?;
        let job = self
            .render_job_repo
            .find_job_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::not_found("Render job not found"))?;
        Ok(to_render_job_dto(&job))
    }

    pub async fn list_project_render_jobs(
        &self,
        project_id_raw: &str,
    ) -> DomainResult<Vec<RenderJobDto>> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let _ = self.load_project_or_err(project_id).await?;
        let jobs = self
            .render_job_repo
            .list_jobs_for_project(project_id)
            .await?;
        Ok(jobs.iter().map(to_render_job_dto).collect())
    }

    pub async fn export_render_output(
        &self,
        project_id_raw: &str,
        dest_path: &Path,
    ) -> DomainResult<String> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let project = self.load_project_or_err(project_id).await?;
        let render = project
            .latest_render
            .ok_or_else(|| DomainError::not_found("No rendered output available to export"))?;

        let source_abs = self
            .storage
            .resolve_project_relative(project_id, &render.relative_path)?;
        self.storage.export_file(&source_abs, dest_path).await?;
        info!(project_id = %project_id, "Exported rendered MP4");
        Ok(dest_path.display().to_string())
    }
}
