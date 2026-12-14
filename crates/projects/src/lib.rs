#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod entity;
mod models;
mod validation;

pub use models::{
    CameraVideoAsset, Folder, MasterAudioAsset, Project, ProjectRepository, ProjectStatus,
    RenderOutput, TrackMetadata, TrackUpdate,
};
pub use validation::{
    validate_brand_override, validate_folder_name, validate_optional_artist, validate_project_name,
    validate_track_title,
};

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_domain::{ThemeId, Timestamp, TrackSlot};
    use djcs_media::{AudioMetadata, VideoMetadata};
    use djcs_templates::TemplateId;

    fn ts() -> Timestamp {
        Timestamp::parse_rfc3339("2026-12-11T12:00:00.000Z").unwrap()
    }

    fn dummy_video() -> CameraVideoAsset {
        CameraVideoAsset {
            original_filename: "camera.mp4".to_string(),
            stored_relative_path: "source/camera.mp4".to_string(),
            mime_type: "video/mp4".to_string(),
            file_size_bytes: 1024,
            imported_at: ts(),
            metadata: VideoMetadata {
                duration_seconds: 10.0,
                width: 1920,
                height: 1080,
                fps: 30.0,
                codec: "h264".to_string(),
                pixel_format: Some("yuv420p".to_string()),
                has_audio: true,
                file_size_bytes: 1024,
            },
        }
    }

    fn dummy_audio() -> MasterAudioAsset {
        MasterAudioAsset {
            original_filename: "master.wav".to_string(),
            stored_relative_path: "source/master.wav".to_string(),
            mime_type: "audio/wav".to_string(),
            file_size_bytes: 2048,
            imported_at: ts(),
            metadata: AudioMetadata {
                duration_seconds: 12.0,
                sample_rate: 48000,
                channels: 2,
                codec: "pcm_s16le".to_string(),
                bit_rate: Some(1_536_000),
                file_size_bytes: 2048,
            },
        }
    }

    #[test]
    fn enforces_project_lifecycle_and_preserves_latest_render_on_failure() {
        let mut project = Project::create(
            "  Club Set  ",
            ThemeId::default(),
            TemplateId::Transition,
            ts(),
        )
        .unwrap();
        assert_eq!(project.name, "Club Set");
        assert_eq!(project.status, ProjectStatus::Draft);
        assert!(project.ensure_ready_for_render().is_err());

        project.set_camera_video(dummy_video(), ts());
        assert_eq!(project.status, ProjectStatus::Draft);

        project.set_master_audio(dummy_audio(), ts());
        assert_eq!(project.status, ProjectStatus::MediaImported);

        project.update_sync_offset(150, ts()).unwrap();
        assert_eq!(project.status, ProjectStatus::Synced);

        project.mark_rendering(ts()).unwrap();
        assert_eq!(project.status, ProjectStatus::Rendering);
        assert_eq!(
            project.ensure_ready_for_render().unwrap_err().code,
            djcs_domain::DomainErrorCode::Conflict
        );

        let output = RenderOutput {
            relative_path: "renders/render-1.mp4".to_string(),
            rendered_at: ts(),
            video: dummy_video().metadata,
            file_size_bytes: 4096,
        };
        project.mark_rendered(output.clone(), ts());
        assert_eq!(project.status, ProjectStatus::Rendered);

        project.mark_rendering(ts()).unwrap();
        project.mark_render_failed(ts());
        assert_eq!(project.status, ProjectStatus::RenderFailed);
        assert_eq!(project.latest_render, Some(output));
    }

    #[test]
    fn preserves_artwork_path_when_updating_track_titles() {
        let mut project =
            Project::create("Mix", ThemeId::default(), TemplateId::Transition, ts()).unwrap();
        project.set_track_artwork(TrackSlot::Slot1, "assets/track-1.png".to_string(), ts());
        project
            .update_tracks(
                &[TrackUpdate {
                    slot: TrackSlot::Slot1,
                    title: "New Title".to_string(),
                    artist: Some("Artist".to_string()),
                }],
                ts(),
            )
            .unwrap();

        let t1 = project
            .tracks
            .iter()
            .find(|t| t.slot == TrackSlot::Slot1)
            .unwrap();
        assert_eq!(t1.title, "New Title");
        assert_eq!(
            t1.artwork_relative_path.as_deref(),
            Some("assets/track-1.png")
        );
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(Project::create("   ", ThemeId::default(), TemplateId::Transition, ts()).is_err());
        assert!(Project::create(
            &"a".repeat(121),
            ThemeId::default(),
            TemplateId::Transition,
            ts()
        )
        .is_err());

        let mut project =
            Project::create("Valid", ThemeId::default(), TemplateId::Transition, ts()).unwrap();
        assert!(project.update_tracks(&[], ts()).is_err());
        assert!(project
            .update_template_settings(None, None, Some(Some("x".repeat(41))), ts())
            .is_err());
    }

    #[test]
    fn restores_zero_offset_synced_project_after_cancellation() {
        let t0 = Timestamp::parse_rfc3339("2026-01-01T00:00:00Z").unwrap();
        let t1 = Timestamp::parse_rfc3339("2026-01-01T00:00:01Z").unwrap();
        let t2 = Timestamp::parse_rfc3339("2026-01-01T00:00:02Z").unwrap();
        let t3 = Timestamp::parse_rfc3339("2026-01-01T00:00:03Z").unwrap();
        let mut project = Project::create(
            "Zero Offset",
            ThemeId::default(),
            TemplateId::Transition,
            t0,
        )
        .unwrap();

        let mut cam = dummy_video();
        cam.imported_at = t1;
        let mut aud = dummy_audio();
        aud.imported_at = t1;
        project.set_camera_video(cam, t1);
        project.set_master_audio(aud, t1);
        assert_eq!(project.status, ProjectStatus::MediaImported);

        project.update_sync_offset(0, t2).unwrap();
        assert_eq!(project.status, ProjectStatus::Synced);

        project.mark_rendering(t3).unwrap();
        project.restore_after_cancellation_or_interruption(t3);
        assert_eq!(project.status, ProjectStatus::Synced);
    }
}
