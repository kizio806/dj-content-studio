use djcs_application::{ApplicationService, MediaLimits};
use djcs_database::SqliteDatabase;
use djcs_image_processing::RustImageProcessor;
use djcs_job_system::{LocalRenderScheduler, RenderSchedulerDeps};
use djcs_media_ffmpeg::FfmpegAdapter;
use djcs_media_ffprobe::FfprobeAdapter;
use djcs_storage::{AppDirectories, LocalProjectStorage};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AppState {
    pub app: Arc<ApplicationService>,
    pub dirs: AppDirectories,
    pub ffprobe: Arc<FfprobeAdapter>,
    pub scheduler: Arc<LocalRenderScheduler>,
    pub db: Arc<SqliteDatabase>,
}

impl AppState {
    pub async fn initialize(
        dirs: AppDirectories,
        event_sink: Arc<dyn djcs_application::RenderEventSink>,
    ) -> Result<Self, String> {
        dirs.ensure_created()
            .await
            .map_err(|e| format!("Storage init failed: {e}"))?;

        let db = Arc::new(
            SqliteDatabase::open(&dirs.database_path)
                .await
                .map_err(|e| format!("Database init failed: {e}"))?,
        );
        let settings = djcs_application::SettingsStore::get_settings(db.as_ref())
            .await
            .map_err(|e| format!("Settings initialization failed: {e}"))?;

        let storage = Arc::new(LocalProjectStorage::new(dirs.clone()));
        let ffprobe = Arc::new(FfprobeAdapter::new(
            settings.ffmpeg_custom_path,
            settings.ffprobe_custom_path,
        ));
        let ffmpeg = Arc::new(FfmpegAdapter::new(
            Arc::clone(&ffprobe),
            Duration::from_secs(600),
        ));
        let images = Arc::new(RustImageProcessor::new());
        let scheduler = Arc::new(LocalRenderScheduler::new(RenderSchedulerDeps {
            project_repo: db.clone(),
            render_job_repo: db.clone(),
            storage: storage.clone(),
            theme_repo: storage.clone(),
            media_inspector: ffprobe.clone(),
            image_processor: images.clone(),
            renderer: ffmpeg,
            event_sink,
            dirs: dirs.clone(),
            max_concurrent_jobs: 1,
        }));

        let app = Arc::new(ApplicationService {
            project_repo: db.clone(),
            render_job_repo: db.clone(),
            storage: storage.clone(),
            media_inspector: ffprobe.clone(),
            image_processor: images,
            theme_repo: storage,
            render_scheduler: scheduler.clone(),
            settings_store: db.clone(),
            limits: MediaLimits::default(),
        });

        Ok(Self {
            app,
            dirs,
            ffprobe,
            scheduler,
            db,
        })
    }

    pub async fn shutdown(&self) {
        self.scheduler.shutdown(Duration::from_secs(5)).await;
        self.db.close().await;
    }
}
