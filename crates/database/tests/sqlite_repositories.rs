#![allow(clippy::unwrap_used, clippy::expect_used)]

use djcs_application::SettingsStore;
use djcs_contracts::AppSettingsDto;
use djcs_database::SqliteDatabase;
use djcs_domain::{ThemeId, Timestamp, TrackSlot};
use djcs_projects::{Folder, Project, ProjectRepository, TrackUpdate};
use djcs_rendering::{RenderJob, RenderJobRepository, RenderJobStatus};
use djcs_templates::TemplateId;
use tempfile::TempDir;

#[tokio::test]
async fn persists_projects_tracks_render_jobs_settings_and_backup() {
    let tmp = TempDir::new().unwrap();
    let db = SqliteDatabase::open(&tmp.path().join("studio.sqlite3"))
        .await
        .unwrap();

    let ts = Timestamp::now();
    let mut project =
        Project::create("SQLite Mix", ThemeId::default(), TemplateId::Transition, ts).unwrap();
    project
        .update_tracks(
            &[TrackUpdate {
                slot: TrackSlot::Slot1,
                title: "Acid Anthem".to_string(),
                artist: Some("DJ Test".to_string()),
            }],
            ts,
        )
        .unwrap();

    db.save_project(&project).await.unwrap();
    let loaded = db.find_project_by_id(project.id).await.unwrap().unwrap();
    assert_eq!(loaded.name, "SQLite Mix");
    assert_eq!(loaded.tracks[0].title, "Acid Anthem");

    let job = RenderJob::new_queued(
        project.id,
        project.template_id,
        project.theme_id.clone(),
        ts,
    );
    db.create_job(&job).await.unwrap();
    assert_eq!(db.list_active_jobs().await.unwrap().len(), 1);

    let mut updated_job = job.clone();
    updated_job
        .transition(
            RenderJobStatus::Interrupted,
            "interrupted",
            0,
            Some("Crash recovery".to_string()),
            None,
            Timestamp::now(),
        )
        .unwrap();
    db.update_job(&updated_job).await.unwrap();
    assert!(db.list_active_jobs().await.unwrap().is_empty());

    let settings = AppSettingsDto {
        ffmpeg_custom_path: Some("/usr/bin/ffmpeg".to_string()),
        ffprobe_custom_path: None,
    };
    db.save_settings(&settings).await.unwrap();
    assert_eq!(db.get_settings().await.unwrap(), settings);

    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '_sqlx%' ORDER BY name",
    )
    .fetch_all(db.pool())
    .await
    .unwrap();
    let table_names: Vec<&str> = tables.iter().map(|(n,)| n.as_str()).collect();
    assert_eq!(
        table_names,
        vec![
            "app_settings",
            "folders",
            "projects",
            "render_jobs",
            "tracks"
        ]
    );

    let backup_path = tmp.path().join("backups/backup.sqlite3");
    db.backup_to(&backup_path).await.unwrap();
    assert!(backup_path.exists());
}

#[tokio::test]
async fn opens_special_character_paths_batches_list_projects_and_guards_terminal_jobs() {
    let tmp = TempDir::new().unwrap();
    // F-03: Directory path with '#', spaces, and URI-reserved characters must open cleanly without
    // URI parsing failures (`?` is forbidden in Windows filenames, so use `&` on Windows).
    let special_dir = if cfg!(windows) {
        "#studio dir & v=1"
    } else {
        "#studio dir?v=1"
    };
    let special_db_path = tmp.path().join(special_dir).join("data.sqlite3");
    let db = SqliteDatabase::open(&special_db_path).await.unwrap();

    // F-04: Batch list_projects across 5 projects preserves ordering and exact tracks
    for idx in 0..5 {
        let ts =
            Timestamp::parse_rfc3339(&format!("2026-12-11T10:00:{:02}.000Z", idx * 10)).unwrap();
        let mut p = Project::create(
            &format!("Set {idx}"),
            ThemeId::default(),
            TemplateId::Transition,
            ts,
        )
        .unwrap();
        p.update_tracks(
            &[
                TrackUpdate {
                    slot: TrackSlot::Slot1,
                    title: format!("Opener {idx}"),
                    artist: Some("Artist".to_string()),
                },
                TrackUpdate {
                    slot: TrackSlot::Slot2,
                    title: format!("Closer {idx}"),
                    artist: None,
                },
            ],
            ts,
        )
        .unwrap();
        db.save_project(&p).await.unwrap();
    }

    let listed = db.list_projects().await.unwrap();
    assert_eq!(listed.len(), 5);
    assert_eq!(listed[0].name, "Set 4");
    assert_eq!(listed[0].tracks.len(), 2);
    assert_eq!(listed[0].tracks[0].title, "Opener 4");
    assert_eq!(listed[4].name, "Set 0");
    assert_eq!(listed[4].tracks[1].title, "Closer 0");

    // F-01: Terminal render job cannot be overwritten by stale Processing update
    let mut job = RenderJob::new_queued(
        listed[0].id,
        TemplateId::Transition,
        ThemeId::default(),
        Timestamp::now(),
    );
    db.create_job(&job).await.unwrap();
    job.transition(
        RenderJobStatus::Preparing,
        "prep",
        10,
        None,
        None,
        Timestamp::now(),
    )
    .unwrap();
    job.transition(
        RenderJobStatus::Processing,
        "proc",
        40,
        None,
        None,
        Timestamp::now(),
    )
    .unwrap();
    let stale_snapshot = job.clone();

    job.transition(
        RenderJobStatus::Validating,
        "val",
        98,
        None,
        None,
        Timestamp::now(),
    )
    .unwrap();
    job.transition(
        RenderJobStatus::Completed,
        "completed",
        100,
        None,
        None,
        Timestamp::now(),
    )
    .unwrap();
    db.update_job(&job).await.unwrap();

    // Attempt stale out-of-order overwrite
    db.update_job(&stale_snapshot).await.unwrap();
    let persisted = db.find_job_by_id(job.id).await.unwrap().unwrap();
    assert_eq!(persisted.status, RenderJobStatus::Completed);
    assert_eq!(persisted.progress_percent, 100);

    // Atomic backup creation and safe overwrite of existing backup
    let backup_path = tmp.path().join("backups/studio.sqlite3");
    db.backup_to(&backup_path).await.unwrap();
    assert!(backup_path.exists());
    db.backup_to(&backup_path).await.unwrap();
    let backup_db = SqliteDatabase::open(&backup_path).await.unwrap();
    assert_eq!(backup_db.list_projects().await.unwrap().len(), 5);

    // SQLite foreign key & track slot CHECK constraint enforcement
    let fk_err = sqlx::query(
        "INSERT INTO tracks (project_id, slot, title, artist, artwork_relative_path) VALUES ('nonexistent', 1, 'T', NULL, NULL)",
    )
    .execute(db.pool())
    .await
    .unwrap_err();
    assert!(fk_err.to_string().contains("FOREIGN KEY"));

    let slot_err = sqlx::query(
        "INSERT INTO tracks (project_id, slot, title, artist, artwork_relative_path) VALUES (?, 3, 'Invalid', NULL, NULL)",
    )
    .bind(listed[0].id.to_string())
    .execute(db.pool())
    .await
    .unwrap_err();
    assert!(slot_err.to_string().contains("CHECK"));

    // Folder persistence, ON DELETE SET NULL preservation, and unique project/folder constraints
    let folder = Folder::create("Club Archive", Timestamp::now()).unwrap();
    db.save_folder(&folder).await.unwrap();
    assert!(db
        .folder_name_exists("  club archive ", None)
        .await
        .unwrap());

    let mut moved = db.find_project_by_id(listed[0].id).await.unwrap().unwrap();
    moved.move_to_folder(Some(folder.id), Timestamp::now());
    db.save_project(&moved).await.unwrap();
    assert_eq!(
        db.find_project_by_id(moved.id)
            .await
            .unwrap()
            .unwrap()
            .folder_id,
        Some(folder.id)
    );

    assert!(db.delete_folder(folder.id).await.unwrap());
    assert_eq!(
        db.find_project_by_id(moved.id)
            .await
            .unwrap()
            .unwrap()
            .folder_id,
        None
    );

    // Unique project name violation translates cleanly to Conflict
    let mut dup = Project::create(
        "Set 0",
        ThemeId::default(),
        TemplateId::Transition,
        Timestamp::now(),
    )
    .unwrap();
    let conflict = db.save_project(&dup).await.unwrap_err();
    assert_eq!(conflict.code, djcs_domain::DomainErrorCode::Conflict);
    dup.name = "Unique Set".to_string();
    db.save_project(&dup).await.unwrap();
}
