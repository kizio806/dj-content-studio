use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::{CreateProjectInputDto, FolderDto, ProjectDto};
use tauri::State;

#[tauri::command]
pub async fn create_project(
    state: State<'_, AppState>,
    input: CreateProjectInputDto,
) -> CommandResult<ProjectDto> {
    state.app.create_project(input).await.map_err(map_err)
}

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> CommandResult<Vec<ProjectDto>> {
    state.app.list_projects().await.map_err(map_err)
}

#[tauri::command]
pub async fn get_project(
    state: State<'_, AppState>,
    project_id: String,
) -> CommandResult<ProjectDto> {
    state.app.get_project(&project_id).await.map_err(map_err)
}

#[tauri::command]
pub async fn list_folders(state: State<'_, AppState>) -> CommandResult<Vec<FolderDto>> {
    state.app.list_folders().await.map_err(map_err)
}

#[tauri::command]
pub async fn create_folder(state: State<'_, AppState>, name: String) -> CommandResult<FolderDto> {
    state.app.create_folder(&name).await.map_err(map_err)
}

#[tauri::command]
pub async fn rename_folder(
    state: State<'_, AppState>,
    folder_id: String,
    name: String,
) -> CommandResult<FolderDto> {
    state
        .app
        .rename_folder(&folder_id, &name)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn delete_folder(state: State<'_, AppState>, folder_id: String) -> CommandResult<()> {
    state.app.delete_folder(&folder_id).await.map_err(map_err)
}

#[tauri::command]
pub async fn move_project_to_folder(
    state: State<'_, AppState>,
    project_id: String,
    folder_id: Option<String>,
) -> CommandResult<ProjectDto> {
    state
        .app
        .move_project_to_folder(&project_id, folder_id.as_deref())
        .await
        .map_err(map_err)
}
