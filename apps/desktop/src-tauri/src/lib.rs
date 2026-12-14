#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod commands;
pub mod errors;
pub mod events;
pub mod lifecycle;
pub mod protocol;
pub mod state;

use events::TauriRenderEventSink;
use lifecycle::{init_tracing, resolve_app_directories, run_startup_recovery};
use state::AppState;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("appmedia", |ctx, request, responder| {
            protocol::handle_media_protocol(ctx.app_handle().clone(), request, responder);
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let dirs = resolve_app_directories(&handle)?;
            let sink = Arc::new(TauriRenderEventSink::new(handle.clone()));

            let app_state = tauri::async_runtime::block_on(async move {
                let state = AppState::initialize(dirs, sink).await?;
                run_startup_recovery(&state).await;
                Ok::<AppState, String>(state)
            })?;

            handle.manage(app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::projects::create_project,
            commands::projects::list_projects,
            commands::projects::get_project,
            commands::projects::list_folders,
            commands::projects::create_folder,
            commands::projects::rename_folder,
            commands::projects::delete_folder,
            commands::projects::move_project_to_folder,
            commands::media::import_camera_video,
            commands::media::import_master_audio,
            commands::media::check_media_tools,
            commands::tracks::update_tracks,
            commands::tracks::import_track_artwork,
            commands::tracks::read_rekordbox_collection,
            commands::sync::update_sync_offset,
            commands::templates::list_themes,
            commands::templates::get_transition_template_spec,
            commands::templates::update_template_settings,
            commands::renders::start_render,
            commands::renders::cancel_render,
            commands::renders::get_render_job,
            commands::renders::list_project_render_jobs,
            commands::renders::export_render_output,
            commands::system::get_app_settings,
            commands::system::update_app_settings,
            commands::system::get_app_paths,
        ])
        .build(tauri::generate_context!())
        .map(|app| {
            let shutdown_started = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let shutdown_completed = Arc::new(std::sync::atomic::AtomicBool::new(false));
            app.run(move |app_handle, event| match event {
                tauri::RunEvent::ExitRequested { api, .. } => {
                    if !shutdown_completed.load(std::sync::atomic::Ordering::SeqCst) {
                        api.prevent_exit();
                        if !shutdown_started.swap(true, std::sync::atomic::Ordering::SeqCst) {
                            let handle = app_handle.clone();
                            let completed = Arc::clone(&shutdown_completed);
                            tauri::async_runtime::spawn(async move {
                                if let Some(state) = handle.try_state::<AppState>() {
                                    state.shutdown().await;
                                }
                                completed.store(true, std::sync::atomic::Ordering::SeqCst);
                                handle.exit(0);
                            });
                        }
                    }
                }
                tauri::RunEvent::Exit
                    if !shutdown_completed.load(std::sync::atomic::Ordering::SeqCst)
                        && !shutdown_started.swap(true, std::sync::atomic::Ordering::SeqCst) =>
                {
                    if let Some(state) = app_handle.try_state::<AppState>() {
                        tauri::async_runtime::block_on(state.shutdown());
                    }
                    shutdown_completed.store(true, std::sync::atomic::Ordering::SeqCst);
                }
                _ => {}
            });
        })
        .unwrap_or_else(|err| {
            tracing::error!(error = %err, "Failed running DJ Content Studio desktop application");
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_application::RenderEventSink;
    use djcs_contracts::{
        CreateProjectInputDto, MediaKindDto, RenderEventDto, RenderJobStatusDto, TemplateIdDto,
    };
    use djcs_storage::AppDirectories;
    use djcs_test_support::{generate_synthetic_camera_mp4, generate_synthetic_master_wav};
    use std::path::PathBuf;
    use std::sync::Mutex;
    use tempfile::TempDir;

    struct TestEventSink(Arc<Mutex<Vec<RenderEventDto>>>);

    impl RenderEventSink for TestEventSink {
        fn emit(&self, event: RenderEventDto) {
            if let Ok(mut guard) = self.0.lock() {
                guard.push(event);
            }
        }
    }

    #[tokio::test]
    async fn app_state_initializes_persists_and_completes_real_desktop_workflow() {
        let tmp = TempDir::new().unwrap();
        let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("themes");
        let dirs = AppDirectories::from_root(tmp.path().join("desktop_data"), themes_dir);
        let events = Arc::new(Mutex::new(Vec::new()));
        let state = AppState::initialize(dirs, Arc::new(TestEventSink(Arc::clone(&events))))
            .await
            .unwrap();

        run_startup_recovery(&state).await;

        let cam = tmp.path().join("camera.mp4");
        let wav = tmp.path().join("master.wav");
        generate_synthetic_camera_mp4(&cam, 1.5).await.unwrap();
        generate_synthetic_master_wav(&wav, 2.0).await.unwrap();

        let proj = state
            .app
            .create_project(CreateProjectInputDto {
                name: "Desktop Integration".to_string(),
                theme_id: "default".to_string(),
                template_id: TemplateIdDto::Transition,
                folder_id: None,
            })
            .await
            .unwrap();

        state.app.import_camera_video(&proj.id, &cam).await.unwrap();
        state.app.import_master_audio(&proj.id, &wav).await.unwrap();

        let (cam_path, cam_mime) = state
            .app
            .resolve_media_file_path(&proj.id, MediaKindDto::Camera)
            .await
            .unwrap();
        assert!(cam_path.exists());
        assert_eq!(cam_mime, "video/mp4");

        let job = state.app.start_render(&proj.id).await.unwrap();
        let mut final_job = job.clone();
        for _ in 0..150 {
            final_job = state.app.get_render_job(&job.id).await.unwrap();
            if final_job.status == RenderJobStatusDto::Completed
                || final_job.status == RenderJobStatusDto::Failed
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
        assert_eq!(
            final_job.status,
            RenderJobStatusDto::Completed,
            "Render failed with error: {:?}",
            final_job.error_message
        );
        assert!(!events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn app_state_shutdown_cancels_active_render_and_closes_database() {
        let tmp = TempDir::new().unwrap();
        let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("themes");
        let dirs = AppDirectories::from_root(tmp.path().join("data"), themes_dir);
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::new(TestEventSink(events));
        let state = AppState::initialize(dirs.clone(), sink).await.unwrap();

        let cam = tmp.path().join("camera.mp4");
        let wav = tmp.path().join("master.wav");
        generate_synthetic_camera_mp4(&cam, 4.0).await.unwrap();
        generate_synthetic_master_wav(&wav, 4.0).await.unwrap();

        let proj = state
            .app
            .create_project(CreateProjectInputDto {
                name: "Shutdown Test".to_string(),
                theme_id: "default".to_string(),
                template_id: TemplateIdDto::Transition,
                folder_id: None,
            })
            .await
            .unwrap();
        state.app.import_camera_video(&proj.id, &cam).await.unwrap();
        state.app.import_master_audio(&proj.id, &wav).await.unwrap();

        let stale_temp = dirs.temp_dir.join("render-stale-test");
        tokio::fs::create_dir_all(&stale_temp).await.unwrap();

        let job = state.app.start_render(&proj.id).await.unwrap();
        state.shutdown().await;

        assert!(!stale_temp.exists());
        assert!(state.db.pool().is_closed());

        // Re-open AppState to verify persisted job and project state after shutdown
        let reopened = AppState::initialize(
            dirs,
            Arc::new(TestEventSink(Arc::new(Mutex::new(Vec::new())))),
        )
        .await
        .unwrap();
        let persisted_job = reopened.app.get_render_job(&job.id).await.unwrap();
        assert!(!matches!(
            persisted_job.status,
            RenderJobStatusDto::Queued
                | RenderJobStatusDto::Preparing
                | RenderJobStatusDto::Processing
                | RenderJobStatusDto::Validating
        ));
    }
}
