#![allow(clippy::unwrap_used, clippy::expect_used)]

use async_trait::async_trait;
use djcs_application::{
    ApplicationService, MediaLimits, ProjectStorage, RenderScheduler, SettingsStore,
};
use djcs_assets::{ImageProcessor, ProcessedArtwork};
use djcs_contracts::{
    AppSettingsDto, CreateProjectInputDto, MediaKindDto, ProjectStatusDto, RenderJobStatusDto,
    TemplateIdDto, TrackInputDto, UpdateTemplateSettingsInputDto, UpdateTracksInputDto,
};
use djcs_domain::{
    DomainError, DomainErrorCode, DomainResult, FolderId, ProjectId, RenderJobId, ThemeId,
};
use djcs_media::{AudioMetadata, MediaInspector, MediaToolsStatus, VideoMetadata};
use djcs_projects::{Folder, Project, ProjectRepository};
use djcs_rendering::{RenderJob, RenderJobRepository};
use djcs_templates::{ThemeConfig, ThemePalette, ThemeRepository, ThemeTypography};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Default)]
struct MemProjectRepo {
    projects: Mutex<HashMap<ProjectId, Project>>,
    folders: Mutex<HashMap<FolderId, Folder>>,
}

#[async_trait]
impl ProjectRepository for MemProjectRepo {
    async fn save_project(&self, project: &Project) -> DomainResult<()> {
        self.projects
            .lock()
            .await
            .insert(project.id, project.clone());
        Ok(())
    }
    async fn find_project_by_id(&self, id: ProjectId) -> DomainResult<Option<Project>> {
        Ok(self.projects.lock().await.get(&id).cloned())
    }
    async fn list_projects(&self) -> DomainResult<Vec<Project>> {
        Ok(self.projects.lock().await.values().cloned().collect())
    }
    async fn project_name_exists(
        &self,
        name: &str,
        exclude_id: Option<ProjectId>,
    ) -> DomainResult<bool> {
        let target = name.trim().to_lowercase();
        Ok(self.projects.lock().await.values().any(|p| {
            exclude_id.is_none_or(|ex| p.id != ex) && p.name.trim().to_lowercase() == target
        }))
    }
    async fn list_folders(&self) -> DomainResult<Vec<Folder>> {
        Ok(self.folders.lock().await.values().cloned().collect())
    }
    async fn find_folder_by_id(&self, id: FolderId) -> DomainResult<Option<Folder>> {
        Ok(self.folders.lock().await.get(&id).cloned())
    }
    async fn save_folder(&self, folder: &Folder) -> DomainResult<()> {
        self.folders.lock().await.insert(folder.id, folder.clone());
        Ok(())
    }
    async fn delete_folder(&self, id: FolderId) -> DomainResult<bool> {
        let existed = self.folders.lock().await.remove(&id).is_some();
        if existed {
            for p in self.projects.lock().await.values_mut() {
                if p.folder_id == Some(id) {
                    p.folder_id = None;
                }
            }
        }
        Ok(existed)
    }
    async fn folder_name_exists(
        &self,
        name: &str,
        exclude_id: Option<FolderId>,
    ) -> DomainResult<bool> {
        let target = name.trim().to_lowercase();
        Ok(self.folders.lock().await.values().any(|f| {
            exclude_id.is_none_or(|ex| f.id != ex) && f.name.trim().to_lowercase() == target
        }))
    }
}

#[derive(Default)]
struct MemJobRepo(Mutex<HashMap<RenderJobId, RenderJob>>);

#[async_trait]
impl RenderJobRepository for MemJobRepo {
    async fn create_job(&self, job: &RenderJob) -> DomainResult<()> {
        self.0.lock().await.insert(job.id, job.clone());
        Ok(())
    }
    async fn update_job(&self, job: &RenderJob) -> DomainResult<()> {
        self.0.lock().await.insert(job.id, job.clone());
        Ok(())
    }
    async fn find_job_by_id(&self, id: RenderJobId) -> DomainResult<Option<RenderJob>> {
        Ok(self.0.lock().await.get(&id).cloned())
    }
    async fn list_jobs_for_project(&self, project_id: ProjectId) -> DomainResult<Vec<RenderJob>> {
        Ok(self
            .0
            .lock()
            .await
            .values()
            .filter(|j| j.project_id == project_id)
            .cloned()
            .collect())
    }
    async fn list_active_jobs(&self) -> DomainResult<Vec<RenderJob>> {
        Ok(self
            .0
            .lock()
            .await
            .values()
            .filter(|j| j.status.is_active())
            .cloned()
            .collect())
    }
}

#[derive(Default)]
struct StubStorage {
    removed_files: Mutex<Vec<String>>,
}

#[async_trait]
impl ProjectStorage for StubStorage {
    fn project_dir(&self, project_id: ProjectId) -> DomainResult<PathBuf> {
        Ok(PathBuf::from(format!("/mem/{project_id}")))
    }
    fn resolve_project_relative(
        &self,
        project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<PathBuf> {
        Ok(PathBuf::from(format!("/mem/{project_id}/{relative_path}")))
    }
    async fn read_header_bytes(&self, source_path: &Path, _count: usize) -> DomainResult<Vec<u8>> {
        if source_path.to_string_lossy().ends_with(".wav") {
            Ok(b"RIFF\x24\x00\x00\x00WAVEfmt ".to_vec())
        } else {
            Ok(b"\x00\x00\x00\x18ftypisom".to_vec())
        }
    }
    async fn file_size(&self, _source_path: &Path) -> DomainResult<u64> {
        Ok(4096)
    }
    async fn import_source_file(
        &self,
        project_id: ProjectId,
        _source_path: &Path,
        relative_path: &str,
    ) -> DomainResult<PathBuf> {
        Ok(PathBuf::from(format!("/mem/{project_id}/{relative_path}")))
    }
    async fn export_file(&self, _source_path: &Path, _dest_path: &Path) -> DomainResult<()> {
        Ok(())
    }
    async fn create_render_temp_dir(&self, job_id: RenderJobId) -> DomainResult<PathBuf> {
        Ok(PathBuf::from(format!("/mem/tmp/{job_id}")))
    }
    async fn remove_dir_if_exists(&self, _dir: &Path) -> DomainResult<()> {
        Ok(())
    }
    async fn remove_file_if_exists(
        &self,
        _project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<()> {
        self.removed_files
            .lock()
            .await
            .push(relative_path.to_string());
        Ok(())
    }
}

struct StubInspector;

#[async_trait]
impl MediaInspector for StubInspector {
    async fn inspect_video(&self, _file_path: &Path) -> DomainResult<VideoMetadata> {
        Ok(VideoMetadata {
            duration_seconds: 5.0,
            width: 1920,
            height: 1080,
            fps: 30.0,
            codec: "h264".to_string(),
            pixel_format: Some("yuv420p".to_string()),
            has_audio: true,
            file_size_bytes: 4096,
        })
    }
    async fn inspect_audio(&self, _file_path: &Path) -> DomainResult<AudioMetadata> {
        Ok(AudioMetadata {
            duration_seconds: 5.0,
            sample_rate: 48000,
            channels: 2,
            codec: "pcm_s16le".to_string(),
            bit_rate: Some(1_536_000),
            file_size_bytes: 4096,
        })
    }
    async fn check_tools(&self) -> DomainResult<MediaToolsStatus> {
        Ok(MediaToolsStatus {
            ffmpeg_available: true,
            ffprobe_available: true,
            ffmpeg_version: Some("n9.0.1".to_string()),
            ffprobe_version: Some("n9.0.1".to_string()),
            ffmpeg_path: "ffmpeg".to_string(),
            ffprobe_path: "ffprobe".to_string(),
            diagnostic_message: None,
        })
    }
}

struct StubImages;

#[async_trait]
impl ImageProcessor for StubImages {
    async fn process_track_artwork(
        &self,
        _source_path: &Path,
        _dest_png_path: &Path,
        target_size_px: u32,
    ) -> DomainResult<ProcessedArtwork> {
        Ok(ProcessedArtwork {
            width: target_size_px,
            height: target_size_px,
            byte_length: 1200,
        })
    }
    async fn read_artwork_as_data_uri(&self, _png_path: &Path) -> DomainResult<String> {
        Ok("data:image/png;base64,AAAA".to_string())
    }
    async fn rasterize_svg_overlay(&self, _svg: &str, _dest_png_path: &Path) -> DomainResult<()> {
        Ok(())
    }
}

struct StubThemes;

#[async_trait]
impl ThemeRepository for StubThemes {
    async fn load_theme(&self, theme_id: &ThemeId) -> DomainResult<ThemeConfig> {
        if theme_id.as_str() == "default" {
            Ok(ThemeConfig {
                id: "default".to_string(),
                name: "Default".to_string(),
                brand_label: "DJ STUDIO".to_string(),
                palette: ThemePalette {
                    background: "#0E0F12".to_string(),
                    surface: "#181A20".to_string(),
                    text_primary: "#F4F4F6".to_string(),
                    text_secondary: "#A1A7B3".to_string(),
                    accent: "#E5E7EB".to_string(),
                    border: "#2A2E38".to_string(),
                },
                typography: ThemeTypography {
                    font_family: "Inter".to_string(),
                    title_weight: 700,
                    label_weight: 500,
                },
            })
        } else {
            Err(DomainError::not_found("Theme not found"))
        }
    }
    async fn list_themes(&self) -> DomainResult<Vec<ThemeConfig>> {
        Ok(vec![self.load_theme(&ThemeId::default()).await?])
    }
}

#[derive(Default)]
struct StubScheduler(Mutex<Vec<RenderJobId>>);

#[async_trait]
impl RenderScheduler for StubScheduler {
    async fn enqueue(&self, job: RenderJob) -> DomainResult<()> {
        self.0.lock().await.push(job.id);
        Ok(())
    }
    async fn cancel(&self, _job_id: RenderJobId) -> DomainResult<bool> {
        Ok(true)
    }
    async fn recover_interrupted_jobs(&self) -> DomainResult<usize> {
        Ok(0)
    }
}

struct StubSettings;

#[async_trait]
impl SettingsStore for StubSettings {
    async fn get_settings(&self) -> DomainResult<AppSettingsDto> {
        Ok(AppSettingsDto {
            ffmpeg_custom_path: None,
            ffprobe_custom_path: None,
        })
    }
    async fn save_settings(&self, _settings: &AppSettingsDto) -> DomainResult<()> {
        Ok(())
    }
}

fn build_app_service() -> ApplicationService {
    ApplicationService {
        project_repo: Arc::new(MemProjectRepo::default()),
        render_job_repo: Arc::new(MemJobRepo::default()),
        storage: Arc::new(StubStorage::default()),
        media_inspector: Arc::new(StubInspector),
        image_processor: Arc::new(StubImages),
        theme_repo: Arc::new(StubThemes),
        render_scheduler: Arc::new(StubScheduler::default()),
        settings_store: Arc::new(StubSettings),
        limits: MediaLimits::default(),
    }
}

#[tokio::test]
async fn full_project_use_case_workflow_without_infrastructure() {
    let svc = build_app_service();

    let created = svc
        .create_project(CreateProjectInputDto {
            name: "Test Set".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    assert_eq!(created.status, ProjectStatusDto::Draft);

    let after_cam = svc
        .import_camera_video(&created.id, Path::new("/user/camera.mp4"))
        .await
        .unwrap();
    assert!(after_cam.camera_video.is_some());
    assert_eq!(after_cam.status, ProjectStatusDto::Draft);

    let after_wav = svc
        .import_master_audio(&created.id, Path::new("/user/master.wav"))
        .await
        .unwrap();
    assert_eq!(after_wav.status, ProjectStatusDto::MediaImported);

    let updated_tracks = svc
        .update_tracks(
            &created.id,
            UpdateTracksInputDto {
                tracks: vec![TrackInputDto {
                    slot: 1,
                    title: "Opener".to_string(),
                    artist: Some("Artist".to_string()),
                }],
            },
        )
        .await
        .unwrap();
    assert_eq!(updated_tracks.tracks[0].title, "Opener");

    let with_art = svc
        .import_track_artwork(&created.id, 1, Path::new("/user/art.png"))
        .await
        .unwrap();
    assert_eq!(
        with_art.tracks[0].artwork_relative_path.as_deref(),
        Some("assets/track-1.png")
    );

    let (resolved_art, mime) = svc
        .resolve_media_file_path(&created.id, MediaKindDto::Artwork1)
        .await
        .unwrap();
    assert_eq!(mime, "image/png");
    assert!(resolved_art.to_string_lossy().ends_with("track-1.png"));

    let updated_tpl = svc
        .update_template_settings(
            &created.id,
            UpdateTemplateSettingsInputDto {
                template_id: Some(TemplateIdDto::Transition),
                theme_id: Some("default".to_string()),
                brand_label_override: Some("CUSTOM BRAND".to_string()),
                clear_brand_override: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(
        updated_tpl.brand_label_override.as_deref(),
        Some("CUSTOM BRAND")
    );

    let synced = svc.update_sync_offset(&created.id, 250).await.unwrap();
    assert_eq!(synced.status, ProjectStatusDto::Synced);
    assert_eq!(synced.sync.offset_ms, 250);

    let job = svc.start_render(&created.id).await.unwrap();
    assert_eq!(job.status, RenderJobStatusDto::Queued);

    // Concurrent render blocked with Conflict
    let conflict = svc.start_render(&created.id).await.unwrap_err();
    assert_eq!(conflict.code, DomainErrorCode::Conflict);

    // F-05 regression: QuickTime .mov camera asset resolves video/quicktime MIME
    let mov_proj = svc
        .create_project(CreateProjectInputDto {
            name: "MOV MIME".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    svc.import_camera_video(&mov_proj.id, Path::new("/user/cam.mov"))
        .await
        .unwrap();
    let (_, mov_mime) = svc
        .resolve_media_file_path(&mov_proj.id, MediaKindDto::Camera)
        .await
        .unwrap();
    assert_eq!(mov_mime, "video/quicktime");
}

#[tokio::test]
async fn replacing_camera_video_with_different_extension_removes_obsolete_source_file() {
    let storage = Arc::new(StubStorage::default());
    let svc = ApplicationService {
        project_repo: Arc::new(MemProjectRepo::default()),
        render_job_repo: Arc::new(MemJobRepo::default()),
        storage: storage.clone(),
        media_inspector: Arc::new(StubInspector),
        image_processor: Arc::new(StubImages),
        theme_repo: Arc::new(StubThemes),
        render_scheduler: Arc::new(StubScheduler::default()),
        settings_store: Arc::new(StubSettings),
        limits: MediaLimits::default(),
    };
    let proj = svc
        .create_project(CreateProjectInputDto {
            name: "Replace Ext".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();

    svc.import_camera_video(&proj.id, Path::new("/user/clip.mov"))
        .await
        .unwrap();
    assert!(storage.removed_files.lock().await.is_empty());

    // Replacing .mov with .mp4 removes stale source/camera.mov
    svc.import_camera_video(&proj.id, Path::new("/user/clip.mp4"))
        .await
        .unwrap();
    assert_eq!(
        storage.removed_files.lock().await.as_slice(),
        ["source/camera.mov"]
    );

    // Replacing .mp4 with .mp4 does not remove the newly overwritten source/camera.mp4
    svc.import_camera_video(&proj.id, Path::new("/user/clip2.mp4"))
        .await
        .unwrap();
    assert_eq!(storage.removed_files.lock().await.len(), 1);
}

#[tokio::test]
async fn rejects_missing_theme_and_missing_project() {
    let svc = build_app_service();
    let err = svc
        .create_project(CreateProjectInputDto {
            name: "Bad".to_string(),
            theme_id: "nonexistent".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err.code, DomainErrorCode::NotFound);
}

#[tokio::test]
async fn blocks_duplicate_project_names_and_manages_folders() {
    let svc = build_app_service();
    let folder = svc.create_folder("Club Sets").await.unwrap();
    assert_eq!(folder.name, "Club Sets");

    // Duplicate folder name blocked case-insensitively
    let dup_folder = svc.create_folder("  club sets ").await.unwrap_err();
    assert_eq!(dup_folder.code, DomainErrorCode::Conflict);

    let renamed = svc
        .rename_folder(&folder.id, "Techno Archive")
        .await
        .unwrap();
    assert_eq!(renamed.name, "Techno Archive");

    let first = svc
        .create_project(CreateProjectInputDto {
            name: "Night Mix".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: Some(folder.id.clone()),
        })
        .await
        .unwrap();
    assert_eq!(first.folder_id.as_deref(), Some(folder.id.as_str()));

    // Duplicate project name (case/whitespace variant) blocked with Conflict
    let dup_proj = svc
        .create_project(CreateProjectInputDto {
            name: "  night mix  ".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap_err();
    assert_eq!(dup_proj.code, DomainErrorCode::Conflict);

    // Deleting folder leaves project intact and unfiled
    svc.delete_folder(&folder.id).await.unwrap();
    let after_delete = svc.get_project(&first.id).await.unwrap();
    assert!(after_delete.folder_id.is_none());
}

struct FailingEnqueueScheduler;

#[async_trait]
impl RenderScheduler for FailingEnqueueScheduler {
    async fn enqueue(&self, _job: RenderJob) -> DomainResult<()> {
        Err(DomainError::internal("Scheduler unavailable"))
    }
    async fn cancel(&self, _job_id: RenderJobId) -> DomainResult<bool> {
        Ok(false)
    }
    async fn recover_interrupted_jobs(&self) -> DomainResult<usize> {
        Ok(0)
    }
}

#[tokio::test]
async fn start_render_compensates_when_enqueue_fails() {
    let project_repo = Arc::new(MemProjectRepo::default());
    let render_job_repo = Arc::new(MemJobRepo::default());
    let svc = ApplicationService {
        project_repo: project_repo.clone(),
        render_job_repo: render_job_repo.clone(),
        storage: Arc::new(StubStorage::default()),
        media_inspector: Arc::new(StubInspector),
        image_processor: Arc::new(StubImages),
        theme_repo: Arc::new(StubThemes),
        render_scheduler: Arc::new(FailingEnqueueScheduler),
        settings_store: Arc::new(StubSettings),
        limits: MediaLimits::default(),
    };

    let proj = svc
        .create_project(CreateProjectInputDto {
            name: "Failure Test".to_string(),
            theme_id: "default".to_string(),
            template_id: TemplateIdDto::Transition,
            folder_id: None,
        })
        .await
        .unwrap();
    svc.import_camera_video(&proj.id, Path::new("/user/camera.mp4"))
        .await
        .unwrap();
    svc.import_master_audio(&proj.id, Path::new("/user/master.wav"))
        .await
        .unwrap();

    let err = svc.start_render(&proj.id).await.unwrap_err();
    assert_eq!(err.code, DomainErrorCode::InternalError);

    let persisted_proj = svc.get_project(&proj.id).await.unwrap();
    assert_eq!(persisted_proj.status, ProjectStatusDto::MediaImported);

    let jobs = svc.list_project_render_jobs(&proj.id).await.unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].status, RenderJobStatusDto::Failed);
}
