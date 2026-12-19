#![allow(clippy::unwrap_used, clippy::expect_used)]

use djcs_application::{
    ApplicationService, MediaLimits, RenderEventSink, RenderScheduler, SettingsStore,
};
use djcs_contracts::{CreateProjectInputDto, RenderEventDto, RenderJobStatusDto, TemplateIdDto};
use djcs_database::SqliteDatabase;
use djcs_domain::{RenderJobId, ThemeId};
use djcs_image_processing::RustImageProcessor;
use djcs_job_system::{LocalRenderScheduler, RenderSchedulerDeps};
use djcs_media_ffmpeg::FfmpegAdapter;
use djcs_media_ffprobe::FfprobeAdapter;
use djcs_rendering::RenderJobRepository;
use djcs_storage::{AppDirectories, LocalProjectStorage};
use djcs_test_support::{generate_synthetic_camera_mp4, generate_synthetic_master_wav};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

struct TestSink(Arc<Mutex<Vec<RenderEventDto>>>);

impl RenderEventSink for TestSink {
    fn emit(&self, event: RenderEventDto) {
        if let Ok(mut guard) = self.0.lock() {
            guard.push(event);
        }
    }
}

async fn setup_harness(
    tmp: &TempDir,
) -> (
    AppDirectories,
    Arc<SqliteDatabase>,
    Arc<LocalRenderScheduler>,
    ApplicationService,
) {
    let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("themes");
    let dirs = AppDirectories::from_root(tmp.path().join("app_data"), themes_dir);
    let db_path = dirs.database_path.clone();

    dirs.ensure_created().await.unwrap();
    let db = Arc::new(SqliteDatabase::open(&db_path).await.unwrap());

    let storage = Arc::new(LocalProjectStorage::new(dirs.clone()));
    let ffprobe = Arc::new(FfprobeAdapter::new(None, None));
    let ffmpeg = Arc::new(FfmpegAdapter::new(
        Arc::clone(&ffprobe),
        Duration::from_secs(60),
    ));
    let images = Arc::new(RustImageProcessor::new());
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::new(TestSink(events));

    let scheduler = Arc::new(LocalRenderScheduler::new(RenderSchedulerDeps {
        project_repo: db.clone(),
        render_job_repo: db.clone(),
        storage: storage.clone(),
        theme_repo: storage.clone(),
        media_inspector: ffprobe.clone(),
        image_processor: images.clone(),
        renderer: ffmpeg,
        event_sink: sink,
        dirs: dirs.clone(),
        max_concurrent_jobs: 1,
    }));

    let app = ApplicationService {
        project_repo: db.clone(),
        render_job_repo: db.clone(),
        storage,
        media_inspector: ffprobe,
        image_processor: images,
        theme_repo: Arc::new(LocalProjectStorage::new(dirs.clone())),
        render_scheduler: scheduler.clone(),
        settings_store: db.clone() as Arc<dyn SettingsStore>,
        limits: MediaLimits::default(),
    };

    (dirs, db, scheduler, app)
}

#[tokio::test]
async fn preserves_original_source_files_and_cleans_orphaned_temp_dirs_on_recovery() {
    let tmp = TempDir::new().unwrap();
    let (dirs, db, scheduler, app) = setup_harness(&tmp).await;

    let cam_orig = tmp.path().join("user_originals/camera.mp4");
    let wav_orig = tmp.path().join("user_originals/master.wav");
    tokio::fs::create_dir_all(cam_orig.parent().unwrap())
        .await
        .unwrap();
    generate_synthetic_camera_mp4(&cam_orig, 1.5).await.unwrap();
    generate_synthetic_master_wav(&wav_orig, 2.0).await.unwrap();

    let cam_before = tokio::fs::read(&cam_orig).await.unwrap();
    let wav_before = tokio::fs::read(&wav_orig).await.unwrap();

    let project = app
        .create_project(CreateProjectInputDto {
            name: "Immutability Check".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    app.import_camera_video(&project.id, &cam_orig)
        .await
        .unwrap();
    app.import_master_audio(&project.id, &wav_orig)
        .await
        .unwrap();

    // Originals outside managed workspace must remain byte-for-byte identical
    assert_eq!(tokio::fs::read(&cam_orig).await.unwrap(), cam_before);
    assert_eq!(tokio::fs::read(&wav_orig).await.unwrap(), wav_before);

    // Orphan temp directory cleanup on startup recovery
    let orphan_dir = dirs.temp_dir.join(format!("render-{}", RenderJobId::new()));
    tokio::fs::create_dir_all(&orphan_dir).await.unwrap();
    assert!(orphan_dir.exists());
    let _ = scheduler.recover_interrupted_jobs().await.unwrap();
    assert!(!orphan_dir.exists());

    // Synchronous cancellation guarantees cancel_render returns terminal Cancelled and restores project immediately
    let job = app.start_render(&project.id).await.unwrap();
    let cancelled = app.cancel_render(&job.id).await.unwrap();
    assert_eq!(cancelled.status, RenderJobStatusDto::Cancelled);

    let reloaded = app.get_project(&project.id).await.unwrap();
    assert_eq!(
        reloaded.status,
        djcs_contracts::ProjectStatusDto::MediaImported
    );

    // Immediately verify another render can start cleanly without conflict
    let second_job = app.start_render(&project.id).await.unwrap();
    let _ = app.cancel_render(&second_job.id).await.unwrap();

    let persisted_jobs = db
        .list_jobs_for_project(djcs_domain::ProjectId::parse(&project.id).unwrap())
        .await
        .unwrap();
    assert_eq!(persisted_jobs.len(), 2);
    assert!(ThemeId::default().as_str() == "default");

    // Concurrent queueing (max_concurrent_jobs = 1): enqueue two renders concurrently and verify both finish Completed
    let p2 = app
        .create_project(CreateProjectInputDto {
            name: "Concurrent Queue Project".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    app.import_camera_video(&p2.id, &cam_orig).await.unwrap();
    app.import_master_audio(&p2.id, &wav_orig).await.unwrap();

    let (j1, j2) = tokio::join!(app.start_render(&project.id), app.start_render(&p2.id));
    let j1 = j1.unwrap();
    let j2 = j2.unwrap();
    let id1 = djcs_domain::RenderJobId::parse(&j1.id).unwrap();
    let id2 = djcs_domain::RenderJobId::parse(&j2.id).unwrap();

    for _ in 0..100 {
        let s1 = db.find_job_by_id(id1).await.unwrap().unwrap().status;
        let s2 = db.find_job_by_id(id2).await.unwrap().unwrap().status;
        if s1.is_terminal() && s2.is_terminal() {
            assert_eq!(s1, djcs_rendering::RenderJobStatus::Completed);
            assert_eq!(s2, djcs_rendering::RenderJobStatus::Completed);
            break;
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }

    // Special-character source paths + failed re-render recovery preserve prior valid render
    // (`?` is forbidden in Windows filenames, so use `&` on Windows).
    let (special_dir_name, cam_name, wav_name) = if cfg!(windows) {
        ("Club Set #2 (Live) &", "cam #1 &.mp4", "master #1 &.wav")
    } else {
        ("Club Set #2 (Live)?", "cam #1?.mp4", "master #1?.wav")
    };
    let special_dir = tmp.path().join(special_dir_name);
    tokio::fs::create_dir_all(&special_dir).await.unwrap();
    let special_cam = special_dir.join(cam_name);
    let special_wav = special_dir.join(wav_name);
    generate_synthetic_camera_mp4(&special_cam, 1.5)
        .await
        .unwrap();
    generate_synthetic_master_wav(&special_wav, 2.0)
        .await
        .unwrap();

    let p3 = app
        .create_project(CreateProjectInputDto {
            name: "Special Path Recovery Set".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    app.import_camera_video(&p3.id, &special_cam).await.unwrap();
    app.import_master_audio(&p3.id, &special_wav).await.unwrap();

    let job_ok = app.start_render(&p3.id).await.unwrap();
    let id_ok = djcs_domain::RenderJobId::parse(&job_ok.id).unwrap();
    let mut final_ok = djcs_rendering::RenderJobStatus::Queued;
    for _ in 0..100 {
        final_ok = db.find_job_by_id(id_ok).await.unwrap().unwrap().status;
        if final_ok.is_terminal() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    assert_eq!(final_ok, djcs_rendering::RenderJobStatus::Completed);
    let rendered_project = app.get_project(&p3.id).await.unwrap();
    let first_render_rel = rendered_project
        .latest_render
        .as_ref()
        .expect("Expected completed render output")
        .relative_path
        .clone();

    // Corrupt source copy in storage to force real FFmpeg failure on subsequent render
    let pid3 = djcs_domain::ProjectId::parse(&p3.id).unwrap();
    let stored_cam = dirs
        .projects_dir
        .join(pid3.to_string())
        .join("source/camera.mp4");
    tokio::fs::write(&stored_cam, b"corrupted-mp4-bytes")
        .await
        .unwrap();

    let job_fail = app.start_render(&p3.id).await.unwrap();
    let id_fail = djcs_domain::RenderJobId::parse(&job_fail.id).unwrap();
    let mut failed_job = db.find_job_by_id(id_fail).await.unwrap().unwrap();
    for _ in 0..80 {
        failed_job = db.find_job_by_id(id_fail).await.unwrap().unwrap();
        if failed_job.status.is_terminal() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(failed_job.status, djcs_rendering::RenderJobStatus::Failed);
    let after_fail = app.get_project(&p3.id).await.unwrap();
    assert_eq!(
        after_fail.status,
        djcs_contracts::ProjectStatusDto::RenderFailed
    );
    assert_eq!(
        after_fail.latest_render.as_ref().unwrap().relative_path,
        first_render_rel
    );
}
