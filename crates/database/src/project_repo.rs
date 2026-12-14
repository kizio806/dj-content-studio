use crate::connection::SqliteDatabase;
use crate::mappers::{
    map_serde_err, map_sqlx_err, project_status_to_str, row_to_folder, row_to_project,
    sync_mode_to_str,
};
use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult, FolderId, ProjectId, TrackSlot};
use djcs_projects::{Folder, Project, ProjectRepository, TrackMetadata};
use sqlx::Row;
use std::collections::HashMap;

#[async_trait]
impl ProjectRepository for SqliteDatabase {
    async fn save_project(&self, project: &Project) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx_err)?;

        let cam_json = project
            .camera_video
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(map_serde_err)?;
        let audio_json = project
            .master_audio
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(map_serde_err)?;
        let render_json = project
            .latest_render
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(map_serde_err)?;

        sqlx::query(
            r#"
            INSERT INTO projects (
                id, name, folder_id, status, created_at, updated_at,
                camera_video_json, master_audio_json,
                sync_offset_ms, sync_mode, sync_confidence, sync_updated_at,
                template_id, theme_id, brand_label_override, latest_render_json
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                folder_id = excluded.folder_id,
                status = excluded.status,
                updated_at = excluded.updated_at,
                camera_video_json = excluded.camera_video_json,
                master_audio_json = excluded.master_audio_json,
                sync_offset_ms = excluded.sync_offset_ms,
                sync_mode = excluded.sync_mode,
                sync_confidence = excluded.sync_confidence,
                sync_updated_at = excluded.sync_updated_at,
                template_id = excluded.template_id,
                theme_id = excluded.theme_id,
                brand_label_override = excluded.brand_label_override,
                latest_render_json = excluded.latest_render_json
            "#,
        )
        .bind(project.id.to_string())
        .bind(&project.name)
        .bind(project.folder_id.map(|f| f.to_string()))
        .bind(project_status_to_str(project.status))
        .bind(project.created_at.to_rfc3339())
        .bind(project.updated_at.to_rfc3339())
        .bind(cam_json)
        .bind(audio_json)
        .bind(i64::from(project.sync.offset_ms))
        .bind(sync_mode_to_str(project.sync.mode))
        .bind(project.sync.confidence)
        .bind(project.sync.updated_at.to_rfc3339())
        .bind(project.template_id.as_str())
        .bind(project.theme_id.as_str())
        .bind(&project.brand_label_override)
        .bind(render_json)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx_err)?;

        sqlx::query("DELETE FROM tracks WHERE project_id = ?")
            .bind(project.id.to_string())
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx_err)?;

        for track in &project.tracks {
            sqlx::query(
                "INSERT INTO tracks (project_id, slot, title, artist, artwork_relative_path) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(project.id.to_string())
            .bind(i64::from(track.slot.as_u8()))
            .bind(&track.title)
            .bind(&track.artist)
            .bind(&track.artwork_relative_path)
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx_err)?;
        }

        tx.commit().await.map_err(map_sqlx_err)?;
        Ok(())
    }

    async fn find_project_by_id(&self, id: ProjectId) -> DomainResult<Option<Project>> {
        let row = sqlx::query(
            r#"
            SELECT id, name, folder_id, status, created_at, updated_at,
                   camera_video_json, master_audio_json,
                   sync_offset_ms, sync_mode, sync_confidence, sync_updated_at,
                   template_id, theme_id, brand_label_override, latest_render_json
            FROM projects WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        match row {
            None => Ok(None),
            Some(r) => {
                let tracks = self.fetch_tracks_for_project(&id.to_string()).await?;
                Ok(Some(row_to_project(&r, tracks)?))
            }
        }
    }

    async fn list_projects(&self) -> DomainResult<Vec<Project>> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, folder_id, status, created_at, updated_at,
                   camera_video_json, master_audio_json,
                   sync_offset_ms, sync_mode, sync_confidence, sync_updated_at,
                   template_id, theme_id, brand_label_override, latest_render_json
            FROM projects ORDER BY updated_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        let track_rows = sqlx::query(
            "SELECT project_id, slot, title, artist, artwork_relative_path FROM tracks ORDER BY project_id, slot ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        let mut tracks_by_project: HashMap<String, Vec<TrackMetadata>> = HashMap::new();
        for tr in track_rows {
            let pid: String = tr.try_get("project_id").map_err(map_sqlx_err)?;
            let track = row_to_track(&tr)?;
            tracks_by_project.entry(pid).or_default().push(track);
        }

        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            let pid: String = row.try_get("id").map_err(map_sqlx_err)?;
            let tracks = tracks_by_project.remove(&pid).unwrap_or_default();
            result.push(row_to_project(&row, tracks)?);
        }
        Ok(result)
    }

    async fn project_name_exists(
        &self,
        name: &str,
        exclude_id: Option<ProjectId>,
    ) -> DomainResult<bool> {
        let trimmed = name.trim();
        let row =
            match exclude_id {
                Some(ex) => sqlx::query(
                    "SELECT 1 FROM projects WHERE LOWER(TRIM(name)) = LOWER(?) AND id != ? LIMIT 1",
                )
                .bind(trimmed)
                .bind(ex.to_string())
                .fetch_optional(&self.pool)
                .await,
                None => {
                    sqlx::query("SELECT 1 FROM projects WHERE LOWER(TRIM(name)) = LOWER(?) LIMIT 1")
                        .bind(trimmed)
                        .fetch_optional(&self.pool)
                        .await
                }
            }
            .map_err(map_sqlx_err)?;
        Ok(row.is_some())
    }

    async fn list_folders(&self) -> DomainResult<Vec<Folder>> {
        let rows = sqlx::query(
            "SELECT id, name, created_at, updated_at FROM folders ORDER BY LOWER(name) ASC, created_at ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;
        rows.iter().map(row_to_folder).collect()
    }

    async fn find_folder_by_id(&self, id: FolderId) -> DomainResult<Option<Folder>> {
        let row = sqlx::query("SELECT id, name, created_at, updated_at FROM folders WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_err)?;
        row.as_ref().map(row_to_folder).transpose()
    }

    async fn save_folder(&self, folder: &Folder) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO folders (id, name, created_at, updated_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(folder.id.to_string())
        .bind(&folder.name)
        .bind(folder.created_at.to_rfc3339())
        .bind(folder.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_err)?;
        Ok(())
    }

    async fn delete_folder(&self, id: FolderId) -> DomainResult<bool> {
        let result = sqlx::query("DELETE FROM folders WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_sqlx_err)?;
        Ok(result.rows_affected() > 0)
    }

    async fn folder_name_exists(
        &self,
        name: &str,
        exclude_id: Option<FolderId>,
    ) -> DomainResult<bool> {
        let trimmed = name.trim();
        let row =
            match exclude_id {
                Some(ex) => sqlx::query(
                    "SELECT 1 FROM folders WHERE LOWER(TRIM(name)) = LOWER(?) AND id != ? LIMIT 1",
                )
                .bind(trimmed)
                .bind(ex.to_string())
                .fetch_optional(&self.pool)
                .await,
                None => {
                    sqlx::query("SELECT 1 FROM folders WHERE LOWER(TRIM(name)) = LOWER(?) LIMIT 1")
                        .bind(trimmed)
                        .fetch_optional(&self.pool)
                        .await
                }
            }
            .map_err(map_sqlx_err)?;
        Ok(row.is_some())
    }
}

fn row_to_track(row: &sqlx::sqlite::SqliteRow) -> DomainResult<TrackMetadata> {
    let slot_raw: i64 = row.try_get("slot").map_err(map_sqlx_err)?;
    let slot_u8 = u8::try_from(slot_raw)
        .map_err(|_| DomainError::internal("Invalid track slot stored in DB"))?;
    Ok(TrackMetadata {
        slot: TrackSlot::from_u8(slot_u8)?,
        title: row.try_get("title").map_err(map_sqlx_err)?,
        artist: row.try_get("artist").map_err(map_sqlx_err)?,
        artwork_relative_path: row.try_get("artwork_relative_path").map_err(map_sqlx_err)?,
    })
}

impl SqliteDatabase {
    async fn fetch_tracks_for_project(&self, project_id: &str) -> DomainResult<Vec<TrackMetadata>> {
        let rows = sqlx::query(
            "SELECT slot, title, artist, artwork_relative_path FROM tracks WHERE project_id = ? ORDER BY slot ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        let mut tracks = Vec::with_capacity(rows.len());
        for row in rows {
            tracks.push(row_to_track(&row)?);
        }
        Ok(tracks)
    }
}
