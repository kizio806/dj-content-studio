use djcs_contracts::{
    AudioMetadataDto, AudioSyncStateDto, CameraVideoDto, FolderDto, MasterAudioDto,
    MediaToolsStatusDto, ProjectDto, ProjectStatusDto, RenderJobDto, RenderJobStatusDto,
    RenderOutputDto, SyncModeDto, TemplateIdDto, TemplateSpecDto, ThemeConfigDto, ThemePaletteDto,
    ThemeTypographyDto, TrackMetadataDto, VideoMetadataDto, VideoRegionDto,
};
use djcs_media::{AudioMetadata, MediaToolsStatus, VideoMetadata};
use djcs_projects::{Folder, Project, ProjectStatus, RenderOutput, TrackMetadata};
use djcs_rendering::{RenderJob, RenderJobStatus};
use djcs_synchronization::{AudioSyncState, SyncMode};
use djcs_templates::{TemplateId, ThemeConfig, TransitionTemplateSpec};

#[must_use]
pub fn to_folder_dto(folder: &Folder) -> FolderDto {
    FolderDto {
        id: folder.id.to_string(),
        name: folder.name.clone(),
        created_at: folder.created_at.to_rfc3339(),
        updated_at: folder.updated_at.to_rfc3339(),
    }
}

#[must_use]
pub fn to_project_dto(p: &Project) -> ProjectDto {
    ProjectDto {
        id: p.id.to_string(),
        name: p.name.clone(),
        folder_id: p.folder_id.map(|f| f.to_string()),
        status: to_project_status_dto(p.status),
        created_at: p.created_at.to_rfc3339(),
        updated_at: p.updated_at.to_rfc3339(),
        camera_video: p.camera_video.as_ref().map(|c| CameraVideoDto {
            original_filename: c.original_filename.clone(),
            stored_relative_path: c.stored_relative_path.clone(),
            mime_type: c.mime_type.clone(),
            file_size_bytes: c.file_size_bytes,
            imported_at: c.imported_at.to_rfc3339(),
            metadata: to_video_meta_dto(&c.metadata),
        }),
        master_audio: p.master_audio.as_ref().map(|a| MasterAudioDto {
            original_filename: a.original_filename.clone(),
            stored_relative_path: a.stored_relative_path.clone(),
            mime_type: a.mime_type.clone(),
            file_size_bytes: a.file_size_bytes,
            imported_at: a.imported_at.to_rfc3339(),
            metadata: to_audio_meta_dto(&a.metadata),
        }),
        tracks: p.tracks.iter().map(to_track_dto).collect(),
        sync: to_sync_dto(&p.sync),
        template_id: to_template_id_dto(p.template_id),
        theme_id: p.theme_id.as_str().to_string(),
        brand_label_override: p.brand_label_override.clone(),
        latest_render: p.latest_render.as_ref().map(to_render_output_dto),
    }
}

#[must_use]
pub fn to_render_job_dto(job: &RenderJob) -> RenderJobDto {
    RenderJobDto {
        id: job.id.to_string(),
        project_id: job.project_id.to_string(),
        status: to_job_status_dto(job.status),
        progress_percent: job.progress_percent,
        stage: job.stage.clone(),
        template_id: to_template_id_dto(job.template_id),
        theme_id: job.theme_id.as_str().to_string(),
        created_at: job.created_at.to_rfc3339(),
        updated_at: job.updated_at.to_rfc3339(),
        error_message: job.error_message.clone(),
        output: job.output.as_ref().map(to_render_output_dto),
    }
}

#[must_use]
pub fn to_render_output_dto(o: &RenderOutput) -> RenderOutputDto {
    RenderOutputDto {
        relative_path: o.relative_path.clone(),
        rendered_at: o.rendered_at.to_rfc3339(),
        video: to_video_meta_dto(&o.video),
        file_size_bytes: o.file_size_bytes,
    }
}

#[must_use]
pub fn to_theme_dto(t: &ThemeConfig) -> ThemeConfigDto {
    ThemeConfigDto {
        id: t.id.clone(),
        name: t.name.clone(),
        brand_label: t.brand_label.clone(),
        palette: ThemePaletteDto {
            background: t.palette.background.clone(),
            surface: t.palette.surface.clone(),
            text_primary: t.palette.text_primary.clone(),
            text_secondary: t.palette.text_secondary.clone(),
            accent: t.palette.accent.clone(),
            border: t.palette.border.clone(),
        },
        typography: ThemeTypographyDto {
            font_family: t.typography.font_family.clone(),
            title_weight: t.typography.title_weight,
            label_weight: t.typography.label_weight,
        },
    }
}

#[must_use]
pub fn to_template_spec_dto(s: &TransitionTemplateSpec) -> TemplateSpecDto {
    TemplateSpecDto {
        id: to_template_id_dto(s.id),
        name: s.name.to_string(),
        description: s.description.to_string(),
        width: s.width,
        height: s.height,
        fps: s.fps,
        header_height: s.header_height,
        video_region: VideoRegionDto {
            x: s.video_region.x,
            y: s.video_region.y,
            width: s.video_region.width,
            height: s.video_region.height,
        },
        artwork_size: s.artwork_size,
    }
}

#[must_use]
pub fn to_media_tools_status_dto(s: &MediaToolsStatus) -> MediaToolsStatusDto {
    MediaToolsStatusDto {
        ffmpeg_available: s.ffmpeg_available,
        ffprobe_available: s.ffprobe_available,
        ffmpeg_version: s.ffmpeg_version.clone(),
        ffprobe_version: s.ffprobe_version.clone(),
        ffmpeg_path: s.ffmpeg_path.clone(),
        ffprobe_path: s.ffprobe_path.clone(),
        diagnostic_message: s.diagnostic_message.clone(),
    }
}

#[must_use]
pub const fn to_project_status_dto(status: ProjectStatus) -> ProjectStatusDto {
    match status {
        ProjectStatus::Draft => ProjectStatusDto::Draft,
        ProjectStatus::MediaImported => ProjectStatusDto::MediaImported,
        ProjectStatus::Synced => ProjectStatusDto::Synced,
        ProjectStatus::Rendering => ProjectStatusDto::Rendering,
        ProjectStatus::Rendered => ProjectStatusDto::Rendered,
        ProjectStatus::RenderFailed => ProjectStatusDto::RenderFailed,
    }
}

#[must_use]
pub const fn to_job_status_dto(status: RenderJobStatus) -> RenderJobStatusDto {
    match status {
        RenderJobStatus::Queued => RenderJobStatusDto::Queued,
        RenderJobStatus::Preparing => RenderJobStatusDto::Preparing,
        RenderJobStatus::Processing => RenderJobStatusDto::Processing,
        RenderJobStatus::Validating => RenderJobStatusDto::Validating,
        RenderJobStatus::Completed => RenderJobStatusDto::Completed,
        RenderJobStatus::Failed => RenderJobStatusDto::Failed,
        RenderJobStatus::Cancelled => RenderJobStatusDto::Cancelled,
        RenderJobStatus::Interrupted => RenderJobStatusDto::Interrupted,
    }
}

#[must_use]
pub const fn from_template_dto(t: TemplateIdDto) -> TemplateId {
    match t {
        TemplateIdDto::Transition => TemplateId::Transition,
    }
}

const fn to_template_id_dto(t: TemplateId) -> TemplateIdDto {
    match t {
        TemplateId::Transition => TemplateIdDto::Transition,
    }
}

fn to_track_dto(t: &TrackMetadata) -> TrackMetadataDto {
    TrackMetadataDto {
        slot: t.slot.as_u8(),
        title: t.title.clone(),
        artist: t.artist.clone(),
        artwork_relative_path: t.artwork_relative_path.clone(),
    }
}

fn to_sync_dto(s: &AudioSyncState) -> AudioSyncStateDto {
    AudioSyncStateDto {
        offset_ms: s.offset_ms,
        mode: match s.mode {
            SyncMode::Manual => SyncModeDto::Manual,
            SyncMode::Auto => SyncModeDto::Auto,
        },
        confidence: s.confidence,
        updated_at: s.updated_at.to_rfc3339(),
    }
}

fn to_video_meta_dto(v: &VideoMetadata) -> VideoMetadataDto {
    VideoMetadataDto {
        duration_seconds: v.duration_seconds,
        width: v.width,
        height: v.height,
        fps: v.fps,
        codec: v.codec.clone(),
        pixel_format: v.pixel_format.clone(),
        has_audio: v.has_audio,
        file_size_bytes: v.file_size_bytes,
    }
}

fn to_audio_meta_dto(a: &AudioMetadata) -> AudioMetadataDto {
    AudioMetadataDto {
        duration_seconds: a.duration_seconds,
        sample_rate: a.sample_rate,
        channels: a.channels,
        codec: a.codec.clone(),
        bit_rate: a.bit_rate,
        file_size_bytes: a.file_size_bytes,
    }
}
