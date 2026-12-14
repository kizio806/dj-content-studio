-- Folder management, unique case-insensitive project names, and dj-kizio removal cleanup

CREATE TABLE IF NOT EXISTS folders (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_folders_unique_name
    ON folders (LOWER(TRIM(name)));

ALTER TABLE projects
    ADD COLUMN folder_id TEXT REFERENCES folders(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_projects_folder_id
    ON projects (folder_id);

-- Safely disambiguate any legacy duplicate project names prior to adding unique constraint
WITH numbered AS (
    SELECT
        id,
        TRIM(name) AS base_name,
        ROW_NUMBER() OVER (
            PARTITION BY LOWER(TRIM(name))
            ORDER BY created_at ASC, id ASC
        ) AS dup_rank
    FROM projects
)
UPDATE projects
SET name = (
    SELECT substr(base_name, 1, 108) || ' #' || substr(numbered.id, 1, 6)
    FROM numbered
    WHERE numbered.id = projects.id
)
WHERE id IN (SELECT id FROM numbered WHERE dup_rank > 1);

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_unique_name
    ON projects (LOWER(TRIM(name)));

-- Migrate any projects/jobs previously referencing removed dj-kizio preset cleanly to default
UPDATE projects SET theme_id = 'default' WHERE theme_id = 'dj-kizio';
UPDATE render_jobs SET theme_id = 'default' WHERE theme_id = 'dj-kizio';
