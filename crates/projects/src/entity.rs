use crate::models::{
    CameraVideoAsset, Folder, MasterAudioAsset, Project, ProjectStatus, RenderOutput,
    TrackMetadata, TrackUpdate,
};
use crate::validation::{
    validate_brand_override, validate_folder_name, validate_optional_artist, validate_project_name,
    validate_track_title,
};
use djcs_domain::{DomainError, DomainResult, FolderId, ProjectId, ThemeId, Timestamp, TrackSlot};
use djcs_synchronization::{validate_sync_offset_ms, AudioSyncState, SyncMode};
use djcs_templates::TemplateId;
use std::collections::BTreeMap;

impl Folder {
    pub fn create(name: &str, now: Timestamp) -> DomainResult<Self> {
        let valid_name = validate_folder_name(name)?;
        Ok(Self {
            id: FolderId::new(),
            name: valid_name,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn rename(&mut self, name: &str, now: Timestamp) -> DomainResult<()> {
        self.name = validate_folder_name(name)?;
        self.updated_at = now;
        Ok(())
    }
}

impl Project {
    pub fn create(
        name: &str,
        theme_id: ThemeId,
        template_id: TemplateId,
        now: Timestamp,
    ) -> DomainResult<Self> {
        let valid_name = validate_project_name(name)?;
        Ok(Self {
            id: ProjectId::new(),
            name: valid_name,
            folder_id: None,
            status: ProjectStatus::Draft,
            created_at: now,
            updated_at: now,
            camera_video: None,
            master_audio: None,
            tracks: vec![
                TrackMetadata {
                    slot: TrackSlot::Slot1,
                    title: "Track 1".to_string(),
                    artist: None,
                    artwork_relative_path: None,
                },
                TrackMetadata {
                    slot: TrackSlot::Slot2,
                    title: "Track 2".to_string(),
                    artist: None,
                    artwork_relative_path: None,
                },
            ],
            sync: AudioSyncState {
                offset_ms: 0,
                mode: SyncMode::Manual,
                confidence: None,
                updated_at: now,
            },
            template_id,
            theme_id,
            brand_label_override: None,
            latest_render: None,
        })
    }

    pub fn move_to_folder(&mut self, folder_id: Option<FolderId>, now: Timestamp) {
        self.folder_id = folder_id;
        self.updated_at = now;
    }

    pub fn set_camera_video(&mut self, asset: CameraVideoAsset, now: Timestamp) {
        self.camera_video = Some(asset);
        if self.master_audio.is_some() && self.status == ProjectStatus::Draft {
            self.status = ProjectStatus::MediaImported;
        }
        self.updated_at = now;
    }

    pub fn set_master_audio(&mut self, asset: MasterAudioAsset, now: Timestamp) {
        self.master_audio = Some(asset);
        if self.camera_video.is_some() && self.status == ProjectStatus::Draft {
            self.status = ProjectStatus::MediaImported;
        }
        self.updated_at = now;
    }

    pub fn update_tracks(&mut self, updates: &[TrackUpdate], now: Timestamp) -> DomainResult<()> {
        if updates.is_empty() || updates.len() > 2 {
            return Err(DomainError::validation(
                "Track updates must contain 1 or 2 track entries",
            ));
        }

        let mut map: BTreeMap<TrackSlot, TrackMetadata> =
            self.tracks.drain(..).map(|t| (t.slot, t)).collect();

        for update in updates {
            let valid_title = validate_track_title(&update.title)?;
            let valid_artist = validate_optional_artist(update.artist.as_deref())?;
            let existing_art = map
                .get(&update.slot)
                .and_then(|t| t.artwork_relative_path.clone());

            map.insert(
                update.slot,
                TrackMetadata {
                    slot: update.slot,
                    title: valid_title,
                    artist: valid_artist,
                    artwork_relative_path: existing_art,
                },
            );
        }

        self.tracks = map.into_values().collect();
        self.updated_at = now;
        Ok(())
    }

    pub fn set_track_artwork(&mut self, slot: TrackSlot, rel_path: String, now: Timestamp) {
        let mut map: BTreeMap<TrackSlot, TrackMetadata> =
            self.tracks.drain(..).map(|t| (t.slot, t)).collect();
        let mut entry = map.remove(&slot).unwrap_or_else(|| TrackMetadata {
            slot,
            title: format!("Track {}", slot.as_u8()),
            artist: None,
            artwork_relative_path: None,
        });
        entry.artwork_relative_path = Some(rel_path);
        map.insert(slot, entry);
        self.tracks = map.into_values().collect();
        self.updated_at = now;
    }

    pub fn update_sync_offset(&mut self, offset_ms: i32, now: Timestamp) -> DomainResult<()> {
        let valid = validate_sync_offset_ms(offset_ms)?;
        if self.camera_video.is_some()
            && self.master_audio.is_some()
            && self.status == ProjectStatus::MediaImported
        {
            self.status = ProjectStatus::Synced;
        }
        self.sync = AudioSyncState {
            offset_ms: valid,
            mode: SyncMode::Manual,
            confidence: None,
            updated_at: now,
        };
        self.updated_at = now;
        Ok(())
    }

    pub fn update_template_settings(
        &mut self,
        template_id: Option<TemplateId>,
        theme_id: Option<ThemeId>,
        brand_label_override: Option<Option<String>>,
        now: Timestamp,
    ) -> DomainResult<()> {
        if let Some(tpl) = template_id {
            self.template_id = tpl;
        }
        if let Some(theme) = theme_id {
            self.theme_id = theme;
        }
        if let Some(override_opt) = brand_label_override {
            self.brand_label_override = validate_brand_override(override_opt.as_deref())?;
        }
        self.updated_at = now;
        Ok(())
    }

    pub fn ensure_ready_for_render(&self) -> DomainResult<()> {
        if self.camera_video.is_none() || self.master_audio.is_none() {
            return Err(DomainError::validation(
                "Both camera video and master audio must be imported before rendering",
            ));
        }
        if self.status == ProjectStatus::Rendering {
            return Err(DomainError::conflict(
                "A render job is already active for this project",
            ));
        }
        Ok(())
    }

    pub fn mark_rendering(&mut self, now: Timestamp) -> DomainResult<()> {
        self.ensure_ready_for_render()?;
        self.status = ProjectStatus::Rendering;
        self.updated_at = now;
        Ok(())
    }

    pub fn mark_rendered(&mut self, output: RenderOutput, now: Timestamp) {
        self.status = ProjectStatus::Rendered;
        self.latest_render = Some(output);
        self.updated_at = now;
    }

    pub fn mark_render_failed(&mut self, now: Timestamp) {
        // Keep `latest_render` intact so failed re-render never destroys a previous valid render
        self.status = ProjectStatus::RenderFailed;
        self.updated_at = now;
    }

    pub fn restore_after_cancellation_or_interruption(&mut self, now: Timestamp) {
        self.status = if self.latest_render.is_some() {
            ProjectStatus::Rendered
        } else if let (Some(cam), Some(aud)) = (&self.camera_video, &self.master_audio) {
            if self.sync.offset_ms != 0
                || self.sync.updated_at > self.created_at
                || self.sync.updated_at > cam.imported_at
                || self.sync.updated_at > aud.imported_at
            {
                ProjectStatus::Synced
            } else {
                ProjectStatus::MediaImported
            }
        } else {
            ProjectStatus::Draft
        };
        self.updated_at = now;
    }
}
