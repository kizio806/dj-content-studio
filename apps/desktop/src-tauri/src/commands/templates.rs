use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::{ProjectDto, TemplateSpecDto, ThemeConfigDto, UpdateTemplateSettingsInputDto};
use tauri::State;

#[tauri::command]
pub async fn list_themes(state: State<'_, AppState>) -> CommandResult<Vec<ThemeConfigDto>> {
    state.app.list_themes().await.map_err(map_err)
}

#[tauri::command]
pub async fn get_transition_template_spec(
    state: State<'_, AppState>,
) -> CommandResult<TemplateSpecDto> {
    Ok(state.app.get_transition_template_spec())
}

#[tauri::command]
pub async fn update_template_settings(
    state: State<'_, AppState>,
    project_id: String,
    input: UpdateTemplateSettingsInputDto,
) -> CommandResult<ProjectDto> {
    state
        .app
        .update_template_settings(&project_id, input)
        .await
        .map_err(map_err)
}
