use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::{AppPathsInfoDto, AppSettingsDto};
use tauri::State;

#[tauri::command]
pub async fn get_app_settings(state: State<'_, AppState>) -> CommandResult<AppSettingsDto> {
    state.app.get_settings().await.map_err(map_err)
}

#[tauri::command]
pub async fn update_app_settings(
    state: State<'_, AppState>,
    settings: AppSettingsDto,
) -> CommandResult<AppSettingsDto> {
    let saved = state.app.save_settings(settings).await.map_err(map_err)?;
    state.ffprobe.update_custom_paths(
        saved.ffmpeg_custom_path.clone(),
        saved.ffprobe_custom_path.clone(),
    );
    Ok(saved)
}

#[tauri::command]
pub async fn get_app_paths(state: State<'_, AppState>) -> CommandResult<AppPathsInfoDto> {
    Ok(AppPathsInfoDto {
        data_root: state.dirs.data_root.display().to_string(),
        themes_dir: state.dirs.themes_dir.display().to_string(),
        database_path: state.dirs.database_path.display().to_string(),
    })
}
