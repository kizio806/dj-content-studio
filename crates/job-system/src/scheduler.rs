#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use crate::pipeline::{emit_job_event, execute_render_pipeline, PipelineContext};
use async_trait::async_trait;
use djcs_application::{ProjectStorage, RenderEventSink, RenderScheduler};
use djcs_assets::ImageProcessor;
use djcs_domain::{DomainErrorCode, DomainResult, RenderJobId, Timestamp};
use djcs_media::MediaInspector;
use djcs_projects::ProjectRepository;
use djcs_rendering::{RenderJob, RenderJobRepository, RenderJobStatus, VideoRenderer};
use djcs_storage::AppDirectories;
use djcs_templates::ThemeRepository;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{watch, Mutex, Semaphore};
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

#[derive(Clone)]
struct ActiveJobHandle {
    token: CancellationToken,
    done_rx: watch::Receiver<bool>,
}

struct CompletionSignal(watch::Sender<bool>);

impl Drop for CompletionSignal {
    fn drop(&mut self) {
        let _ = self.0.send(true);
    }
}

pub struct LocalRenderScheduler {
    pub project_repo: Arc<dyn ProjectRepository>,
    pub render_job_repo: Arc<dyn RenderJobRepository>,
    pub storage: Arc<dyn ProjectStorage>,
    pub theme_repo: Arc<dyn ThemeRepository>,
    pub media_inspector: Arc<dyn MediaInspector>,
    pub image_processor: Arc<dyn ImageProcessor>,
    pub renderer: Arc<dyn VideoRenderer>,
    pub event_sink: Arc<dyn RenderEventSink>,
    pub dirs: AppDirectories,
    semaphore: Arc<Semaphore>,
    tokens: Arc<Mutex<HashMap<RenderJobId, ActiveJobHandle>>>,
}

impl std::fmt::Debug for LocalRenderScheduler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalRenderScheduler")
            .field("dirs", &self.dirs)
            .finish_non_exhaustive()
    }
}

pub struct RenderSchedulerDeps {
    pub project_repo: Arc<dyn ProjectRepository>,
    pub render_job_repo: Arc<dyn RenderJobRepository>,
    pub storage: Arc<dyn ProjectStorage>,
    pub theme_repo: Arc<dyn ThemeRepository>,
    pub media_inspector: Arc<dyn MediaInspector>,
    pub image_processor: Arc<dyn ImageProcessor>,
    pub renderer: Arc<dyn VideoRenderer>,
    pub event_sink: Arc<dyn RenderEventSink>,
    pub dirs: AppDirectories,
    pub max_concurrent_jobs: usize,
}

impl std::fmt::Debug for RenderSchedulerDeps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderSchedulerDeps")
            .field("dirs", &self.dirs)
            .field("max_concurrent_jobs", &self.max_concurrent_jobs)
            .finish_non_exhaustive()
    }
}

impl LocalRenderScheduler {
    #[must_use]
    pub fn new(deps: RenderSchedulerDeps) -> Self {
        Self {
            project_repo: deps.project_repo,
            render_job_repo: deps.render_job_repo,
            storage: deps.storage,
            theme_repo: deps.theme_repo,
            media_inspector: deps.media_inspector,
            image_processor: deps.image_processor,
            renderer: deps.renderer,
            event_sink: deps.event_sink,
            dirs: deps.dirs,
            semaphore: Arc::new(Semaphore::new(deps.max_concurrent_jobs.max(1))),
            tokens: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn build_pipeline_context(&self) -> PipelineContext {
        PipelineContext {
            project_repo: Arc::clone(&self.project_repo),
            render_job_repo: Arc::clone(&self.render_job_repo),
            storage: Arc::clone(&self.storage),
            theme_repo: Arc::clone(&self.theme_repo),
            media_inspector: Arc::clone(&self.media_inspector),
            image_processor: Arc::clone(&self.image_processor),
            renderer: Arc::clone(&self.renderer),
            event_sink: Arc::clone(&self.event_sink),
            semaphore: Arc::clone(&self.semaphore),
        }
    }

    async fn cleanup_stale_temp_dirs(&self) {
        if let Ok(mut rd) = tokio::fs::read_dir(&self.dirs.temp_dir).await {
            while let Ok(Some(entry)) = rd.next_entry().await {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with("render-") {
                        let _ = self.storage.remove_dir_if_exists(&entry.path()).await;
                    }
                }
            }
        }
    }

    /// Signals all active render jobs to cancel, waits up to `timeout` for pipeline cleanup,
    /// and removes any remaining `render-*` temporary directories.
    pub async fn shutdown(&self, timeout: Duration) {
        let handles: Vec<ActiveJobHandle> = {
            let guard = self.tokens.lock().await;
            guard.values().cloned().collect()
        };
        for handle in &handles {
            handle.token.cancel();
        }
        let deadline = tokio::time::Instant::now() + timeout;
        for mut handle in handles {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let _ = tokio::time::timeout(remaining, handle.done_rx.wait_for(|done| *done)).await;
        }
        self.cleanup_stale_temp_dirs().await;
    }
}

#[async_trait]
impl RenderScheduler for LocalRenderScheduler {
    async fn enqueue(&self, job: RenderJob) -> DomainResult<()> {
        let token = CancellationToken::new();
        let (done_tx, done_rx) = watch::channel(false);
        self.tokens.lock().await.insert(
            job.id,
            ActiveJobHandle {
                token: token.clone(),
                done_rx,
            },
        );
        emit_job_event(self.event_sink.as_ref(), &job);

        let ctx = self.build_pipeline_context();
        let tokens = Arc::clone(&self.tokens);
        let job_id = job.id;
        let project_id = job.project_id;

        tokio::spawn(async move {
            let _completion = CompletionSignal(done_tx);
            let outcome = execute_render_pipeline(&ctx, job.clone(), token).await;
            tokens.lock().await.remove(&job_id);

            if let Err(err) = outcome {
                let now = Timestamp::now();
                let mut current = ctx
                    .render_job_repo
                    .find_job_by_id(job_id)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or(job);

                let (next_status, stage) = if err.code == DomainErrorCode::Cancelled {
                    (RenderJobStatus::Cancelled, "cancelled")
                } else {
                    (RenderJobStatus::Failed, "failed")
                };

                // Persist project recovery/failure state before marking the job terminal so any
                // observer polling `find_job_by_id` or receiving the terminal event sees the
                // updated project status immediately.
                if let Ok(Some(mut project)) = ctx.project_repo.find_project_by_id(project_id).await
                {
                    if next_status == RenderJobStatus::Cancelled {
                        project.restore_after_cancellation_or_interruption(now);
                    } else {
                        project.mark_render_failed(now);
                    }
                    let _ = ctx.project_repo.save_project(&project).await;
                }

                if current
                    .transition(
                        next_status,
                        stage,
                        current.progress_percent,
                        Some(err.message.clone()),
                        None,
                        now,
                    )
                    .is_ok()
                {
                    let _ = ctx.render_job_repo.update_job(&current).await;
                    emit_job_event(ctx.event_sink.as_ref(), &current);
                }

                if next_status == RenderJobStatus::Failed {
                    error!(job_id = %job_id, error = %err.message, "Render job failed");
                } else {
                    info!(job_id = %job_id, "Render job cancelled");
                }
            }
        });

        Ok(())
    }

    async fn cancel(&self, job_id: RenderJobId) -> DomainResult<bool> {
        let active = self.tokens.lock().await.get(&job_id).cloned();
        if let Some(mut handle) = active {
            handle.token.cancel();
            let _ = tokio::time::timeout(
                Duration::from_secs(5),
                handle.done_rx.wait_for(|done| *done),
            )
            .await;
            return Ok(true);
        }

        // If job was still persisted active without a live handle, transition cleanly
        if let Some(mut job) = self.render_job_repo.find_job_by_id(job_id).await? {
            if job.status.is_active() {
                let now = Timestamp::now();
                job.transition(
                    RenderJobStatus::Cancelled,
                    "cancelled",
                    job.progress_percent,
                    Some("Cancelled".to_string()),
                    None,
                    now,
                )?;
                self.render_job_repo.update_job(&job).await?;
                if let Some(mut project) =
                    self.project_repo.find_project_by_id(job.project_id).await?
                {
                    project.restore_after_cancellation_or_interruption(now);
                    self.project_repo.save_project(&project).await?;
                }
                emit_job_event(self.event_sink.as_ref(), &job);
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn recover_interrupted_jobs(&self) -> DomainResult<usize> {
        let active = self.render_job_repo.list_active_jobs().await?;
        let mut recovered = 0_usize;
        let now = Timestamp::now();

        for mut job in active {
            if job
                .transition(
                    RenderJobStatus::Interrupted,
                    "interrupted",
                    job.progress_percent,
                    Some("Interrupted by unexpected application exit".to_string()),
                    None,
                    now,
                )
                .is_ok()
            {
                self.render_job_repo.update_job(&job).await?;
                if let Some(mut project) =
                    self.project_repo.find_project_by_id(job.project_id).await?
                {
                    project.restore_after_cancellation_or_interruption(now);
                    self.project_repo.save_project(&project).await?;
                }
                emit_job_event(self.event_sink.as_ref(), &job);
                recovered += 1;
            }
        }

        // Clean any orphaned render temp directories left behind by a crash
        self.cleanup_stale_temp_dirs().await;

        Ok(recovered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_application::{ApplicationService, MediaLimits, SettingsStore};
    use djcs_contracts::{CreateProjectInputDto, RenderEventDto, TemplateIdDto};
    use djcs_database::SqliteDatabase;
    use djcs_image_processing::RustImageProcessor;
    use djcs_media_ffmpeg::FfmpegAdapter;
    use djcs_media_ffprobe::FfprobeAdapter;
    use djcs_storage::LocalProjectStorage;
    use djcs_test_support::{generate_synthetic_camera_mp4, generate_synthetic_master_wav};
    use std::path::PathBuf;
    use std::time::Duration;
    use tempfile::TempDir;

    struct CollectingSink(Arc<Mutex<Vec<RenderEventDto>>>);

    impl RenderEventSink for CollectingSink {
        fn emit(&self, event: RenderEventDto) {
            let list = Arc::clone(&self.0);
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.spawn(async move {
                    list.lock().await.push(event);
                });
            }
        }
    }

    #[tokio::test]
    async fn executes_end_to_end_real_render_pipeline_and_crash_recovery() {
        let tmp = TempDir::new().unwrap();
        let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("themes");
        let dirs = AppDirectories::from_root(tmp.path().join("app_data"), themes_dir);
        dirs.ensure_created().await.unwrap();

        let db = Arc::new(SqliteDatabase::open(&dirs.database_path).await.unwrap());
        let storage = Arc::new(LocalProjectStorage::new(dirs.clone()));
        let ffprobe = Arc::new(FfprobeAdapter::new(None, None));
        let ffmpeg = Arc::new(FfmpegAdapter::new(
            Arc::clone(&ffprobe),
            Duration::from_secs(60),
        ));
        let images = Arc::new(RustImageProcessor::new());
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::new(CollectingSink(Arc::clone(&events)));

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
            storage: storage.clone(),
            media_inspector: ffprobe,
            image_processor: images,
            theme_repo: storage,
            render_scheduler: scheduler.clone(),
            settings_store: db.clone() as Arc<dyn SettingsStore>,
            limits: MediaLimits::default(),
        };

        let cam_src = tmp.path().join("cam.mp4");
        let wav_src = tmp.path().join("master.wav");
        generate_synthetic_camera_mp4(&cam_src, 1.5).await.unwrap();
        generate_synthetic_master_wav(&wav_src, 2.0).await.unwrap();

        let proj = app
            .create_project(CreateProjectInputDto {
                name: "Rust Pipeline E2E".to_string(),
                theme_id: "default".to_string(),
                template_id: TemplateIdDto::Transition,
                folder_id: None,
            })
            .await
            .unwrap();
        app.import_camera_video(&proj.id, &cam_src).await.unwrap();
        app.import_master_audio(&proj.id, &wav_src).await.unwrap();
        app.update_sync_offset(&proj.id, 100).await.unwrap();

        let job = app.start_render(&proj.id).await.unwrap();

        let mut final_job = job.clone();
        for _ in 0..150 {
            final_job = app.get_render_job(&job.id).await.unwrap();
            if matches!(
                final_job.status,
                djcs_contracts::RenderJobStatusDto::Completed
                    | djcs_contracts::RenderJobStatusDto::Failed
            ) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }

        assert_eq!(
            final_job.status,
            djcs_contracts::RenderJobStatusDto::Completed,
            "Render failed: {:?}",
            final_job.error_message
        );
        let export_dest = tmp.path().join("exported.mp4");
        app.export_render_output(&proj.id, &export_dest)
            .await
            .unwrap();
        assert!(export_dest.exists());

        // Crash recovery test: insert a stuck 'preparing' job directly and verify startup recovery
        let pid = djcs_domain::ProjectId::parse(&proj.id).unwrap();
        let mut stuck = RenderJob::new_queued(
            pid,
            djcs_templates::TemplateId::Transition,
            djcs_domain::ThemeId::default(),
            Timestamp::now(),
        );
        stuck
            .transition(
                RenderJobStatus::Preparing,
                "prep",
                5,
                None,
                None,
                Timestamp::now(),
            )
            .unwrap();
        db.create_job(&stuck).await.unwrap();

        let recovered_count = scheduler.recover_interrupted_jobs().await.unwrap();
        assert_eq!(recovered_count, 1);
        let recovered_job = db.find_job_by_id(stuck.id).await.unwrap().unwrap();
        assert_eq!(recovered_job.status, RenderJobStatus::Interrupted);
    }
}
