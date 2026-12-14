use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::ProjectDto;
use tauri::State;

#[tauri::command]
pub async fn update_sync_offset(
    state: State<'_, AppState>,
    project_id: String,
    offset_ms: i32,
) -> CommandResult<ProjectDto> {
    state
        .app
        .update_sync_offset(&project_id, offset_ms)
        .await
        .map_err(map_err)
}
