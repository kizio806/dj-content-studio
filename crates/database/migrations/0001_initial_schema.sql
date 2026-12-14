-- DJ Content Studio canonical local SQLite schema

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    camera_video_json TEXT,
    master_audio_json TEXT,
    sync_offset_ms INTEGER NOT NULL DEFAULT 0,
    sync_mode TEXT NOT NULL DEFAULT 'manual',
    sync_confidence REAL,
    sync_updated_at TEXT NOT NULL,
    template_id TEXT NOT NULL,
    theme_id TEXT NOT NULL,
    brand_label_override TEXT,
    latest_render_json TEXT
);

CREATE TABLE IF NOT EXISTS tracks (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    slot INTEGER NOT NULL CHECK (slot IN (1, 2)),
    title TEXT NOT NULL,
    artist TEXT,
    artwork_relative_path TEXT,
    PRIMARY KEY (project_id, slot)
);

CREATE TABLE IF NOT EXISTS render_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    status TEXT NOT NULL,
    progress_percent INTEGER NOT NULL DEFAULT 0,
    stage TEXT NOT NULL,
    template_id TEXT NOT NULL,
    theme_id TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    error_message TEXT,
    output_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_render_jobs_project_created
    ON render_jobs (project_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_render_jobs_status
    ON render_jobs (status);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY NOT NULL,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
