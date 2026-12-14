use crate::errors::{map_err, CommandResult};
use crate::state::AppState;
use djcs_contracts::{ProjectDto, RekordboxTrackDto, UpdateTracksInputDto};
use djcs_rekordbox::read_rekordbox_xml_file;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub async fn update_tracks(
    state: State<'_, AppState>,
    project_id: String,
    input: UpdateTracksInputDto,
) -> CommandResult<ProjectDto> {
    state
        .app
        .update_tracks(&project_id, input)
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn import_track_artwork(
    state: State<'_, AppState>,
    project_id: String,
    slot: u8,
    source_path: String,
) -> CommandResult<ProjectDto> {
    state
        .app
        .import_track_artwork(&project_id, slot, &PathBuf::from(source_path))
        .await
        .map_err(map_err)
}

/// Strictly read-only inspection of a user-exported rekordbox XML file.
#[tauri::command]
pub async fn read_rekordbox_collection(xml_path: String) -> CommandResult<Vec<RekordboxTrackDto>> {
    let path = PathBuf::from(xml_path);
    let tracks = tokio::task::spawn_blocking(move || read_rekordbox_xml_file(&path))
        .await
        .map_err(|err| {
            map_err(djcs_domain::DomainError::internal(format!(
                "Failed reading rekordbox XML task: {err}"
            )))
        })?
        .map_err(map_err)?;

    Ok(tracks
        .into_iter()
        .map(|t| RekordboxTrackDto {
            track_id: t.track_id,
            title: t.title,
            artist: t.artist,
            album: t.album,
            genre: t.genre,
            bpm: t.bpm,
            duration_seconds: t.duration_seconds,
        })
        .collect())
}
