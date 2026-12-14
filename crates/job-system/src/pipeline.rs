use djcs_application::{to_job_status_dto, ProjectStorage, RenderEventSink};
use djcs_assets::ImageProcessor;
use djcs_contracts::RenderEventDto;
use djcs_domain::{DomainError, DomainResult, Timestamp};
use djcs_media::MediaInspector;
use djcs_projects::{ProjectRepository, RenderOutput};
use djcs_rendering::{
    RenderExportSettings, RenderJob, RenderJobRepository, RenderJobStatus, RenderTransitionRequest,
    VideoRenderer,
};
use djcs_templates::{
    build_transition_overlay_svg, OverlayTrackInfo, ThemeRepository, TransitionOverlayInput,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, Semaphore};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

pub(crate) struct PipelineContext {
    pub project_repo: Arc<dyn ProjectRepository>,
    pub render_job_repo: Arc<dyn RenderJobRepository>,
    pub storage: Arc<dyn ProjectStorage>,
    pub theme_repo: Arc<dyn ThemeRepository>,
    pub media_inspector: Arc<dyn MediaInspector>,
    pub image_processor: Arc<dyn ImageProcessor>,
    pub renderer: Arc<dyn VideoRenderer>,
    pub event_sink: Arc<dyn RenderEventSink>,
    pub semaphore: Arc<Semaphore>,
}

pub(crate) fn emit_job_event(sink: &dyn RenderEventSink, job: &RenderJob) {
    sink.emit(RenderEventDto {
        job_id: job.id.to_string(),
        project_id: job.project_id.to_string(),
        status: to_job_status_dto(job.status),
        progress_percent: job.progress_percent,
        stage: job.stage.clone(),
        error_message: job.error_message.clone(),
    });
}

pub(crate) async fn execute_render_pipeline(
    ctx: &PipelineContext,
    mut job: RenderJob,
    cancel_token: CancellationToken,
) -> DomainResult<()> {
    let permit = tokio::select! {
        () = cancel_token.cancelled() => {
            return Err(DomainError::cancelled("Render cancelled while waiting in queue"));
        }
        acquired = ctx.semaphore.acquire() => {
            acquired.map_err(|_| DomainError::internal("Render queue closed"))?
        }
    };
    let _permit = permit;

    let tools = ctx.media_inspector.check_tools().await?;
    if !tools.ffmpeg_available || !tools.ffprobe_available {
        return Err(DomainError::media_processing(
            tools
                .diagnostic_message
                .unwrap_or_else(|| "FFmpeg or FFprobe is not installed".to_string()),
        ));
    }

    job.transition(
        RenderJobStatus::Preparing,
        "preparing_overlay",
        5,
        None,
        None,
        Timestamp::now(),
    )?;
    ctx.render_job_repo.update_job(&job).await?;
    emit_job_event(ctx.event_sink.as_ref(), &job);

    let mut project = ctx
        .project_repo
        .find_project_by_id(job.project_id)
        .await?
        .ok_or_else(|| DomainError::not_found("Project no longer exists"))?;

    let camera = project
        .camera_video
        .clone()
        .ok_or_else(|| DomainError::validation("Project is missing camera video"))?;
    let master = project
        .master_audio
        .clone()
        .ok_or_else(|| DomainError::validation("Project is missing master audio"))?;

    let theme = ctx.theme_repo.load_theme(&project.theme_id).await?;
    let mut artwork_data_uris = HashMap::new();
    let mut overlay_tracks = Vec::with_capacity(project.tracks.len());

    for track in &project.tracks {
        if let Some(ref rel) = track.artwork_relative_path {
            if let Ok(art_path) = ctx.storage.resolve_project_relative(project.id, rel) {
                if let Ok(uri) = ctx
                    .image_processor
                    .read_artwork_as_data_uri(&art_path)
                    .await
                {
                    artwork_data_uris.insert(track.slot, uri);
                } else {
                    warn!(
                        project_id = %project.id,
                        slot = track.slot.as_u8(),
                        "Artwork unreadable; falling back to placeholder card"
                    );
                }
            }
        }
        overlay_tracks.push(OverlayTrackInfo {
            slot: track.slot,
            title: track.title.clone(),
            artist: track.artist.clone(),
        });
    }

    let overlay_svg = build_transition_overlay_svg(&TransitionOverlayInput {
        theme: &theme,
        brand_label: project.brand_label_override.as_deref(),
        tracks: &overlay_tracks,
        artwork_data_uris: &artwork_data_uris,
    })?;

    let temp_dir = ctx.storage.create_render_temp_dir(job.id).await?;
    let overlay_png_path = temp_dir.join("overlay.png");

    let pipeline_result: DomainResult<RenderOutput> = async {
        ctx.image_processor
            .rasterize_svg_overlay(&overlay_svg, &overlay_png_path)
            .await?;

        if cancel_token.is_cancelled() {
            return Err(DomainError::cancelled(
                "Render cancelled before FFmpeg execution",
            ));
        }

        job.transition(
            RenderJobStatus::Processing,
            "rendering_video",
            10,
            None,
            None,
            Timestamp::now(),
        )?;
        ctx.render_job_repo.update_job(&job).await?;
        emit_job_event(ctx.event_sink.as_ref(), &job);

        let camera_abs = ctx
            .storage
            .resolve_project_relative(project.id, &camera.stored_relative_path)?;
        let master_abs = ctx
            .storage
            .resolve_project_relative(project.id, &master.stored_relative_path)?;

        let output_rel = format!("renders/render-{}.mp4", job.id);
        let output_abs = ctx
            .storage
            .resolve_project_relative(project.id, &output_rel)?;

        let job_repo = Arc::clone(&ctx.render_job_repo);
        let event_sink = Arc::clone(&ctx.event_sink);
        let job_snapshot = job.clone();
        let last_pct = Arc::new(AtomicU8::new(10));
        let finished_processing = Arc::new(AtomicBool::new(false));
        let cb_finished = Arc::clone(&finished_processing);
        let cb_cancel = cancel_token.clone();
        let (progress_tx, mut progress_rx) = mpsc::unbounded_channel::<RenderJob>();

        let worker_finished = Arc::clone(&finished_processing);
        let worker_cancel = cancel_token.clone();
        let progress_worker = tokio::spawn(async move {
            while let Some(updated) = progress_rx.recv().await {
                if worker_cancel.is_cancelled() || worker_finished.load(Ordering::Acquire) {
                    break;
                }
                let _ = job_repo.update_job(&updated).await;
                if !worker_cancel.is_cancelled() && !worker_finished.load(Ordering::Acquire) {
                    emit_job_event(event_sink.as_ref(), &updated);
                }
            }
        });

        let progress_cb = Arc::new(move |raw_pct: u8| {
            if cb_cancel.is_cancelled() || cb_finished.load(Ordering::Acquire) {
                return;
            }
            let mapped = raw_pct.clamp(10, 95);
            let prev = last_pct.load(Ordering::Relaxed);
            if mapped >= prev + 5 {
                last_pct.store(mapped, Ordering::Relaxed);
                let mut updated = job_snapshot.clone();
                updated.progress_percent = mapped;
                updated.updated_at = Timestamp::now();
                let _ = progress_tx.send(updated);
            }
        });

        let render_res = ctx
            .renderer
            .render_transition(
                RenderTransitionRequest {
                    camera_video_path: camera_abs,
                    master_audio_path: master_abs,
                    overlay_png_path,
                    output_mp4_path: output_abs,
                    offset_ms: project.sync.offset_ms,
                    target_duration_seconds: camera.metadata.duration_seconds,
                    export_settings: RenderExportSettings::default(),
                },
                cancel_token.clone(),
                progress_cb,
            )
            .await;
        finished_processing.store(true, Ordering::Release);
        let _ = progress_worker.await;
        let meta = render_res?;

        job.transition(
            RenderJobStatus::Validating,
            "validating_output",
            98,
            None,
            None,
            Timestamp::now(),
        )?;
        ctx.render_job_repo.update_job(&job).await?;
        emit_job_event(ctx.event_sink.as_ref(), &job);

        Ok(RenderOutput {
            relative_path: output_rel,
            rendered_at: Timestamp::now(),
            file_size_bytes: meta.file_size_bytes,
            video: meta,
        })
    }
    .await;

    let _ = ctx.storage.remove_dir_if_exists(&temp_dir).await;

    let output = pipeline_result?;

    let now = Timestamp::now();
    job.transition(
        RenderJobStatus::Completed,
        "completed",
        100,
        None,
        Some(output.clone()),
        now,
    )?;
    ctx.render_job_repo.update_job(&job).await?;

    project.mark_rendered(output, now);
    ctx.project_repo.save_project(&project).await?;
    emit_job_event(ctx.event_sink.as_ref(), &job);
    info!(job_id = %job.id, project_id = %project.id, "Render job completed");
    Ok(())
}
