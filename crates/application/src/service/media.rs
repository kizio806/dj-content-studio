use crate::mapper::to_project_dto;
use crate::service::ApplicationService;
use djcs_assets::{validate_artwork_bytes_len, DEFAULT_ARTWORK_SIZE_PX};
use djcs_contracts::{MediaKindDto, ProjectDto};
use djcs_domain::{DomainError, DomainResult, ProjectId, Timestamp, TrackSlot};
use djcs_media::{
    validate_camera_filename, validate_file_size, validate_master_audio_filename,
    validate_media_magic_bytes,
};
use djcs_projects::{CameraVideoAsset, MasterAudioAsset};
use std::path::{Path, PathBuf};
use tracing::info;

impl ApplicationService {
    async fn validate_source_media_header(
        &self,
        source_path: &Path,
        ext: &str,
        max_bytes: u64,
        label: &str,
    ) -> DomainResult<()> {
        let size_bytes = self.storage.file_size(source_path).await?;
        validate_file_size(size_bytes, max_bytes, label)?;
        let header = self.storage.read_header_bytes(source_path, 16).await?;
        validate_media_magic_bytes(&header, ext)
    }

    pub async fn import_camera_video(
        &self,
        project_id_raw: &str,
        source_path: &Path,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;
        let (original_filename, ext, mime_type) = validate_camera_filename(source_path)?;

        self.validate_source_media_header(
            source_path,
            ext,
            self.limits.max_video_size_bytes,
            "Camera video",
        )
        .await?;

        let metadata = self.media_inspector.inspect_video(source_path).await?;
        let rel_path = format!("source/camera.{ext}");
        let old_rel_path = project
            .camera_video
            .as_ref()
            .map(|c| c.stored_relative_path.clone());
        let _stored_abs = self
            .storage
            .import_source_file(project_id, source_path, &rel_path)
            .await?;

        let now = Timestamp::now();
        project.set_camera_video(
            CameraVideoAsset {
                original_filename,
                stored_relative_path: rel_path.clone(),
                mime_type: mime_type.to_string(),
                file_size_bytes: metadata.file_size_bytes,
                imported_at: now,
                metadata,
            },
            now,
        );
        self.project_repo.save_project(&project).await?;
        if let Some(old_rel) = old_rel_path {
            if old_rel != rel_path {
                let _ = self
                    .storage
                    .remove_file_if_exists(project_id, &old_rel)
                    .await;
            }
        }
        info!(project_id = %project_id, "Camera video imported into managed storage");
        Ok(to_project_dto(&project))
    }

    pub async fn import_master_audio(
        &self,
        project_id_raw: &str,
        source_path: &Path,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;
        let (original_filename, ext, mime_type) = validate_master_audio_filename(source_path)?;

        self.validate_source_media_header(
            source_path,
            ext,
            self.limits.max_audio_size_bytes,
            "Master audio",
        )
        .await?;

        let metadata = self.media_inspector.inspect_audio(source_path).await?;
        let rel_path = "source/master.wav".to_string();
        let _stored_abs = self
            .storage
            .import_source_file(project_id, source_path, &rel_path)
            .await?;

        let now = Timestamp::now();
        project.set_master_audio(
            MasterAudioAsset {
                original_filename,
                stored_relative_path: rel_path,
                mime_type: mime_type.to_string(),
                file_size_bytes: metadata.file_size_bytes,
                imported_at: now,
                metadata,
            },
            now,
        );
        self.project_repo.save_project(&project).await?;
        info!(project_id = %project_id, "Master WAV audio imported into managed storage");
        Ok(to_project_dto(&project))
    }

    pub async fn import_track_artwork(
        &self,
        project_id_raw: &str,
        slot_num: u8,
        source_path: &Path,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let slot = TrackSlot::from_u8(slot_num)?;
        let mut project = self.load_project_or_err(project_id).await?;

        let size_bytes = self.storage.file_size(source_path).await?;
        validate_artwork_bytes_len(size_bytes, self.limits.max_artwork_size_bytes)?;

        let rel_path = format!("assets/track-{}.png", slot.as_u8());
        let dest_abs = self
            .storage
            .resolve_project_relative(project_id, &rel_path)?;

        self.image_processor
            .process_track_artwork(source_path, &dest_abs, DEFAULT_ARTWORK_SIZE_PX)
            .await?;

        project.set_track_artwork(slot, rel_path, Timestamp::now());
        self.project_repo.save_project(&project).await?;
        info!(project_id = %project_id, slot = slot.as_u8(), "Processed track artwork");
        Ok(to_project_dto(&project))
    }

    /// Resolves a managed project asset path strictly by project ID and typed `MediaKindDto`.
    pub async fn resolve_media_file_path(
        &self,
        project_id_raw: &str,
        kind: MediaKindDto,
    ) -> DomainResult<(PathBuf, &'static str)> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let project = self.load_project_or_err(project_id).await?;

        let (rel_path, mime) = match kind {
            MediaKindDto::Camera => {
                let cam = project
                    .camera_video
                    .as_ref()
                    .ok_or_else(|| DomainError::not_found("Camera video not imported"))?;
                let cam_mime = if cam.mime_type == "video/quicktime" {
                    "video/quicktime"
                } else {
                    "video/mp4"
                };
                (cam.stored_relative_path.as_str(), cam_mime)
            }
            MediaKindDto::MasterAudio => {
                let audio = project
                    .master_audio
                    .as_ref()
                    .ok_or_else(|| DomainError::not_found("Master audio not imported"))?;
                (audio.stored_relative_path.as_str(), "audio/wav")
            }
            MediaKindDto::Render => {
                let render = project
                    .latest_render
                    .as_ref()
                    .ok_or_else(|| DomainError::not_found("No rendered output available"))?;
                (render.relative_path.as_str(), "video/mp4")
            }
            MediaKindDto::Artwork1 => {
                let art = project
                    .tracks
                    .iter()
                    .find(|t| t.slot == TrackSlot::Slot1)
                    .and_then(|t| t.artwork_relative_path.as_deref())
                    .ok_or_else(|| DomainError::not_found("Track 1 artwork not uploaded"))?;
                (art, "image/png")
            }
            MediaKindDto::Artwork2 => {
                let art = project
                    .tracks
                    .iter()
                    .find(|t| t.slot == TrackSlot::Slot2)
                    .and_then(|t| t.artwork_relative_path.as_deref())
                    .ok_or_else(|| DomainError::not_found("Track 2 artwork not uploaded"))?;
                (art, "image/png")
            }
        };

        let abs = self
            .storage
            .resolve_project_relative(project_id, rel_path)?;
        Ok((abs, mime))
    }
}
