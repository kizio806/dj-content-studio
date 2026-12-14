use crate::connection::SqliteDatabase;
use crate::mappers::{job_status_to_str, map_serde_err, map_sqlx_err, row_to_render_job};
use async_trait::async_trait;
use djcs_domain::{DomainResult, ProjectId, RenderJobId};
use djcs_rendering::{RenderJob, RenderJobRepository};

#[async_trait]
impl RenderJobRepository for SqliteDatabase {
    async fn create_job(&self, job: &RenderJob) -> DomainResult<()> {
        let output_json = job
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(map_serde_err)?;

        sqlx::query(
            r#"
            INSERT INTO render_jobs (
                id, project_id, status, progress_percent, stage,
                template_id, theme_id, created_at, updated_at, error_message, output_json
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(job.id.to_string())
        .bind(job.project_id.to_string())
        .bind(job_status_to_str(job.status))
        .bind(i64::from(job.progress_percent))
        .bind(&job.stage)
        .bind(job.template_id.as_str())
        .bind(job.theme_id.as_str())
        .bind(job.created_at.to_rfc3339())
        .bind(job.updated_at.to_rfc3339())
        .bind(&job.error_message)
        .bind(output_json)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(())
    }

    async fn update_job(&self, job: &RenderJob) -> DomainResult<()> {
        let output_json = job
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(map_serde_err)?;

        sqlx::query(
            r#"
            UPDATE render_jobs SET
                status = ?, progress_percent = ?, stage = ?,
                updated_at = ?, error_message = ?, output_json = ?
            WHERE id = ?
              AND status NOT IN ('completed', 'failed', 'cancelled', 'interrupted')
            "#,
        )
        .bind(job_status_to_str(job.status))
        .bind(i64::from(job.progress_percent))
        .bind(&job.stage)
        .bind(job.updated_at.to_rfc3339())
        .bind(&job.error_message)
        .bind(output_json)
        .bind(job.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(())
    }

    async fn find_job_by_id(&self, id: RenderJobId) -> DomainResult<Option<RenderJob>> {
        let row = sqlx::query(
            r#"
            SELECT id, project_id, status, progress_percent, stage,
                   template_id, theme_id, created_at, updated_at, error_message, output_json
            FROM render_jobs WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        row.as_ref().map(row_to_render_job).transpose()
    }

    async fn list_jobs_for_project(&self, project_id: ProjectId) -> DomainResult<Vec<RenderJob>> {
        let rows = sqlx::query(
            r#"
            SELECT id, project_id, status, progress_percent, stage,
                   template_id, theme_id, created_at, updated_at, error_message, output_json
            FROM render_jobs WHERE project_id = ? ORDER BY created_at DESC
            "#,
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        rows.iter().map(row_to_render_job).collect()
    }

    async fn list_active_jobs(&self) -> DomainResult<Vec<RenderJob>> {
        let rows = sqlx::query(
            r#"
            SELECT id, project_id, status, progress_percent, stage,
                   template_id, theme_id, created_at, updated_at, error_message, output_json
            FROM render_jobs
            WHERE status IN ('queued', 'preparing', 'processing', 'validating')
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        rows.iter().map(row_to_render_job).collect()
    }
}
