use djcs_domain::{
    DomainError, DomainResult, FolderId, ProjectId, RenderJobId, ThemeId, Timestamp,
};
use djcs_projects::{
    CameraVideoAsset, Folder, MasterAudioAsset, Project, ProjectStatus, RenderOutput, TrackMetadata,
};
use djcs_rendering::{RenderJob, RenderJobStatus};
use djcs_synchronization::{AudioSyncState, SyncMode};
use djcs_templates::TemplateId;
use sqlx::Row;

pub(crate) fn row_to_project(
    row: &sqlx::sqlite::SqliteRow,
    tracks: Vec<TrackMetadata>,
) -> DomainResult<Project> {
    let id_str: String = row.try_get("id").map_err(map_sqlx_err)?;
    let folder_id_str: Option<String> = row.try_get("folder_id").map_err(map_sqlx_err)?;
    let status_str: String = row.try_get("status").map_err(map_sqlx_err)?;
    let created_str: String = row.try_get("created_at").map_err(map_sqlx_err)?;
    let updated_str: String = row.try_get("updated_at").map_err(map_sqlx_err)?;
    let cam_json: Option<String> = row.try_get("camera_video_json").map_err(map_sqlx_err)?;
    let audio_json: Option<String> = row.try_get("master_audio_json").map_err(map_sqlx_err)?;
    let sync_offset_i64: i64 = row.try_get("sync_offset_ms").map_err(map_sqlx_err)?;
    let sync_mode_str: String = row.try_get("sync_mode").map_err(map_sqlx_err)?;
    let sync_confidence: Option<f64> = row.try_get("sync_confidence").map_err(map_sqlx_err)?;
    let sync_updated_str: String = row.try_get("sync_updated_at").map_err(map_sqlx_err)?;
    let template_str: String = row.try_get("template_id").map_err(map_sqlx_err)?;
    let theme_str: String = row.try_get("theme_id").map_err(map_sqlx_err)?;
    let brand_override: Option<String> =
        row.try_get("brand_label_override").map_err(map_sqlx_err)?;
    let render_json: Option<String> = row.try_get("latest_render_json").map_err(map_sqlx_err)?;

    let camera_video: Option<CameraVideoAsset> = cam_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(map_serde_err)?;
    let master_audio: Option<MasterAudioAsset> = audio_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(map_serde_err)?;
    let latest_render: Option<RenderOutput> = render_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(map_serde_err)?;

    Ok(Project {
        id: ProjectId::parse(&id_str)?,
        name: row.try_get("name").map_err(map_sqlx_err)?,
        folder_id: folder_id_str.as_deref().map(FolderId::parse).transpose()?,
        status: str_to_project_status(&status_str)?,
        created_at: Timestamp::parse_rfc3339(&created_str)?,
        updated_at: Timestamp::parse_rfc3339(&updated_str)?,
        camera_video,
        master_audio,
        tracks,
        sync: AudioSyncState {
            offset_ms: i32::try_from(sync_offset_i64)
                .map_err(|_| DomainError::internal("Invalid sync_offset_ms in DB"))?,
            mode: str_to_sync_mode(&sync_mode_str)?,
            confidence: sync_confidence,
            updated_at: Timestamp::parse_rfc3339(&sync_updated_str)?,
        },
        template_id: TemplateId::parse(&template_str)?,
        theme_id: ThemeId::parse(&theme_str)?,
        brand_label_override: brand_override,
        latest_render,
    })
}

pub(crate) fn row_to_render_job(row: &sqlx::sqlite::SqliteRow) -> DomainResult<RenderJob> {
    let id_str: String = row.try_get("id").map_err(map_sqlx_err)?;
    let pid_str: String = row.try_get("project_id").map_err(map_sqlx_err)?;
    let status_str: String = row.try_get("status").map_err(map_sqlx_err)?;
    let progress_i64: i64 = row.try_get("progress_percent").map_err(map_sqlx_err)?;
    let template_str: String = row.try_get("template_id").map_err(map_sqlx_err)?;
    let theme_str: String = row.try_get("theme_id").map_err(map_sqlx_err)?;
    let created_str: String = row.try_get("created_at").map_err(map_sqlx_err)?;
    let updated_str: String = row.try_get("updated_at").map_err(map_sqlx_err)?;
    let output_json: Option<String> = row.try_get("output_json").map_err(map_sqlx_err)?;

    let output: Option<RenderOutput> = output_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(map_serde_err)?;

    Ok(RenderJob {
        id: RenderJobId::parse(&id_str)?,
        project_id: ProjectId::parse(&pid_str)?,
        status: str_to_job_status(&status_str)?,
        progress_percent: u8::try_from(progress_i64.clamp(0, 100))
            .map_err(|_| DomainError::internal("Invalid progress_percent in DB"))?,
        stage: row.try_get("stage").map_err(map_sqlx_err)?,
        template_id: TemplateId::parse(&template_str)?,
        theme_id: ThemeId::parse(&theme_str)?,
        created_at: Timestamp::parse_rfc3339(&created_str)?,
        updated_at: Timestamp::parse_rfc3339(&updated_str)?,
        error_message: row.try_get("error_message").map_err(map_sqlx_err)?,
        output,
    })
}

pub(crate) const fn project_status_to_str(status: ProjectStatus) -> &'static str {
    match status {
        ProjectStatus::Draft => "draft",
        ProjectStatus::MediaImported => "media_imported",
        ProjectStatus::Synced => "synced",
        ProjectStatus::Rendering => "rendering",
        ProjectStatus::Rendered => "rendered",
        ProjectStatus::RenderFailed => "render_failed",
    }
}

fn str_to_project_status(s: &str) -> DomainResult<ProjectStatus> {
    match s {
        "draft" => Ok(ProjectStatus::Draft),
        "media_imported" => Ok(ProjectStatus::MediaImported),
        "synced" => Ok(ProjectStatus::Synced),
        "rendering" => Ok(ProjectStatus::Rendering),
        "rendered" => Ok(ProjectStatus::Rendered),
        "render_failed" => Ok(ProjectStatus::RenderFailed),
        _ => Err(DomainError::internal(format!(
            "Unknown project status in DB: {s}"
        ))),
    }
}

pub(crate) const fn sync_mode_to_str(mode: SyncMode) -> &'static str {
    match mode {
        SyncMode::Manual => "manual",
        SyncMode::Auto => "auto",
    }
}

fn str_to_sync_mode(s: &str) -> DomainResult<SyncMode> {
    match s {
        "manual" => Ok(SyncMode::Manual),
        "auto" => Ok(SyncMode::Auto),
        _ => Err(DomainError::internal(format!(
            "Unknown sync mode in DB: {s}"
        ))),
    }
}

pub(crate) const fn job_status_to_str(s: RenderJobStatus) -> &'static str {
    match s {
        RenderJobStatus::Queued => "queued",
        RenderJobStatus::Preparing => "preparing",
        RenderJobStatus::Processing => "processing",
        RenderJobStatus::Validating => "validating",
        RenderJobStatus::Completed => "completed",
        RenderJobStatus::Failed => "failed",
        RenderJobStatus::Cancelled => "cancelled",
        RenderJobStatus::Interrupted => "interrupted",
    }
}

fn str_to_job_status(s: &str) -> DomainResult<RenderJobStatus> {
    match s {
        "queued" => Ok(RenderJobStatus::Queued),
        "preparing" => Ok(RenderJobStatus::Preparing),
        "processing" => Ok(RenderJobStatus::Processing),
        "validating" => Ok(RenderJobStatus::Validating),
        "completed" => Ok(RenderJobStatus::Completed),
        "failed" => Ok(RenderJobStatus::Failed),
        "cancelled" => Ok(RenderJobStatus::Cancelled),
        "interrupted" => Ok(RenderJobStatus::Interrupted),
        _ => Err(DomainError::internal(format!(
            "Unknown render job status in DB: {s}"
        ))),
    }
}

pub(crate) fn row_to_folder(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Folder> {
    let id_str: String = row.try_get("id").map_err(map_sqlx_err)?;
    let created_str: String = row.try_get("created_at").map_err(map_sqlx_err)?;
    let updated_str: String = row.try_get("updated_at").map_err(map_sqlx_err)?;
    Ok(Folder {
        id: FolderId::parse(&id_str)?,
        name: row.try_get("name").map_err(map_sqlx_err)?,
        created_at: Timestamp::parse_rfc3339(&created_str)?,
        updated_at: Timestamp::parse_rfc3339(&updated_str)?,
    })
}

pub(crate) fn map_sqlx_err(err: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.is_unique_violation() {
            return DomainError::conflict("An item with this name already exists");
        }
    }
    DomainError::internal(format!("SQLite repository error: {err}"))
}

pub(crate) fn map_serde_err(err: serde_json::Error) -> DomainError {
    DomainError::internal(format!("JSON serialization error in SQLite adapter: {err}"))
}
