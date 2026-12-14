use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::{MediaToolsStatusDto, ProjectDto};
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub async fn import_camera_video(
    state: State<'_, AppState>,
    project_id: String,
    source_path: String,
) -> CommandResult<ProjectDto> {
    state
        .app
        .import_camera_video(&project_id, &PathBuf::from(source_path))
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn import_master_audio(
    state: State<'_, AppState>,
    project_id: String,
    source_path: String,
) -> CommandResult<ProjectDto> {
    state
        .app
        .import_master_audio(&project_id, &PathBuf::from(source_path))
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn check_media_tools(state: State<'_, AppState>) -> CommandResult<MediaToolsStatusDto> {
    state.app.check_media_tools().await.map_err(map_err)
}
