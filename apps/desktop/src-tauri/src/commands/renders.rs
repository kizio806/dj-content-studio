use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::RenderJobDto;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub async fn start_render(
    state: State<'_, AppState>,
    project_id: String,
) -> CommandResult<RenderJobDto> {
    state.app.start_render(&project_id).await.map_err(map_err)
}

#[tauri::command]
pub async fn cancel_render(
    state: State<'_, AppState>,
    job_id: String,
) -> CommandResult<RenderJobDto> {
    state.app.cancel_render(&job_id).await.map_err(map_err)
}

#[tauri::command]
pub async fn get_render_job(
    state: State<'_, AppState>,
    job_id: String,
) -> CommandResult<RenderJobDto> {
    state.app.get_render_job(&job_id).await.map_err(map_err)
}

#[tauri::command]
pub async fn list_project_render_jobs(
    state: State<'_, AppState>,
    project_id: String,
) -> CommandResult<Vec<RenderJobDto>> {
    state
        .app
        .list_project_render_jobs(&project_id)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn export_render_output(
    state: State<'_, AppState>,
    project_id: String,
    dest_path: String,
) -> CommandResult<String> {
    state
        .app
        .export_render_output(&project_id, &PathBuf::from(dest_path))
        .await
        .map_err(map_err)
}
