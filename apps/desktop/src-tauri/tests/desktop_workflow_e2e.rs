#![allow(clippy::unwrap_used, clippy::expect_used)]

use dj_content_studio_desktop_lib::lifecycle::run_startup_recovery;
use dj_content_studio_desktop_lib::state::AppState;
use djcs_application::RenderEventSink;
use djcs_contracts::{
    CreateProjectInputDto, MediaKindDto, ProjectStatusDto, RenderEventDto, RenderJobStatusDto,
    TemplateIdDto, TrackInputDto, UpdateTemplateSettingsInputDto, UpdateTracksInputDto,
};
use djcs_media::MediaInspector;
use djcs_process_manager::{discover_executable, os_args, run_captured, ProcessRequest};
use djcs_storage::AppDirectories;
use djcs_test_support::{generate_synthetic_camera_mp4, generate_synthetic_master_wav};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

struct RecordingSink(Arc<Mutex<Vec<RenderEventDto>>>);

impl RenderEventSink for RecordingSink {
    fn emit(&self, event: RenderEventDto) {
        if let Ok(mut guard) = self.0.lock() {
            guard.push(event);
        }
    }
}

#[tokio::test]
async fn verifies_full_desktop_workflow_and_restart_persistence() {
    let tmp = TempDir::new().unwrap();
    let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("themes");
    let data_root = tmp.path().join("desktop_e2e_data");
    let dirs = AppDirectories::from_root(&data_root, &themes_dir);

    let cam_src = tmp.path().join("user_camera.mp4");
    let wav_src = tmp.path().join("user_master.wav");
    let art_src = tmp.path().join("track_art.png");
    generate_synthetic_camera_mp4(&cam_src, 2.0).await.unwrap();
    generate_synthetic_master_wav(&wav_src, 2.5).await.unwrap();

    // Generate synthetic artwork PNG via FFmpeg
    run_captured(
        ProcessRequest {
            program: discover_executable(None, "ffmpeg"),
            args: os_args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=c=#C83232:s=300x300",
                "-frames:v",
                "1",
                &art_src.to_string_lossy(),
            ]),
            working_dir: None,
            timeout: Duration::from_secs(10),
        },
        CancellationToken::new(),
        None,
    )
    .await
    .unwrap();

    let events = Arc::new(Mutex::new(Vec::new()));
    let project_id: String;

    // Session 1: Create project, import media & artwork, set sync offset, change theme, render, export
    {
        let state =
            AppState::initialize(dirs.clone(), Arc::new(RecordingSink(Arc::clone(&events))))
                .await
                .unwrap();
        run_startup_recovery(&state).await;

        let created = state
            .app
            .create_project(CreateProjectInputDto {
                name: "Desktop Full E2E".to_string(),
                theme_id: "default".to_string(),
                template_id: TemplateIdDto::Transition,
                folder_id: None,
            })
            .await
            .unwrap();
        project_id = created.id.clone();

        state
            .app
            .import_camera_video(&project_id, &cam_src)
            .await
            .unwrap();
        state
            .app
            .import_master_audio(&project_id, &wav_src)
            .await
            .unwrap();

        state
            .app
            .update_tracks(
                &project_id,
                UpdateTracksInputDto {
                    tracks: vec![
                        TrackInputDto {
                            slot: 1,
                            title: "Opening Acid".to_string(),
                            artist: Some("Artist A".to_string()),
                        },
                        TrackInputDto {
                            slot: 2,
                            title: "Main Drop".to_string(),
                            artist: Some("Artist B".to_string()),
                        },
                    ],
                },
            )
            .await
            .unwrap();

        state
            .app
            .import_track_artwork(&project_id, 1, &art_src)
            .await
            .unwrap();

        let synced = state
            .app
            .update_sync_offset(&project_id, 120)
            .await
            .unwrap();
        assert_eq!(synced.status, ProjectStatusDto::Synced);
        assert_eq!(synced.sync.offset_ms, 120);

        let themed = state
            .app
            .update_template_settings(
                &project_id,
                UpdateTemplateSettingsInputDto {
                    template_id: Some(TemplateIdDto::Transition),
                    theme_id: Some("default".to_string()),
                    brand_label_override: None,
                    clear_brand_override: true,
                },
            )
            .await
            .unwrap();
        assert_eq!(themed.theme_id, "default");
        assert!(themed.brand_label_override.is_none());

        let job = state.app.start_render(&project_id).await.unwrap();
        let mut final_job = job.clone();
        for _ in 0..150 {
            final_job = state.app.get_render_job(&job.id).await.unwrap();
            if final_job.status == RenderJobStatusDto::Completed
                || final_job.status == RenderJobStatusDto::Failed
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert_eq!(
            final_job.status,
            RenderJobStatusDto::Completed,
            "Render failed: {:?}",
            final_job.error_message
        );

        let export_path = tmp.path().join("exported-e2e.mp4");
        state
            .app
            .export_render_output(&project_id, &export_path)
            .await
            .unwrap();
        assert!(export_path.exists());

        let vmeta = state.ffprobe.inspect_video(&export_path).await.unwrap();
        assert_eq!(vmeta.width, 1080);
        assert_eq!(vmeta.height, 1920);
        assert_eq!(vmeta.codec, "h264");
        assert!(vmeta.has_audio);

        let ameta = state.ffprobe.inspect_audio(&export_path).await.unwrap();
        assert_eq!(ameta.sample_rate, 48000);
        assert_eq!(ameta.codec, "aac");
    }

    // Session 2: Simulate application restart & verify SQLite state + render history + resolved media
    {
        let state2 = AppState::initialize(dirs, Arc::new(RecordingSink(Arc::clone(&events))))
            .await
            .unwrap();
        run_startup_recovery(&state2).await;

        let reloaded = state2.app.get_project(&project_id).await.unwrap();
        assert_eq!(reloaded.status, ProjectStatusDto::Rendered);
        assert_eq!(reloaded.sync.offset_ms, 120);
        assert_eq!(reloaded.theme_id, "default");
        assert_eq!(reloaded.tracks[0].title, "Opening Acid");
        assert!(reloaded.latest_render.is_some());

        let history = state2
            .app
            .list_project_render_jobs(&project_id)
            .await
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].status, RenderJobStatusDto::Completed);

        let (resolved_render, mime) = state2
            .app
            .resolve_media_file_path(&project_id, MediaKindDto::Render)
            .await
            .unwrap();
        assert!(resolved_render.exists());
        assert_eq!(mime, "video/mp4");
    }
}
