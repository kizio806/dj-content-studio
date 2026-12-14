use crate::connection::SqliteDatabase;
use crate::mappers::{map_serde_err, map_sqlx_err};
use async_trait::async_trait;
use djcs_application::SettingsStore;
use djcs_contracts::AppSettingsDto;
use djcs_domain::{DomainResult, Timestamp};
use sqlx::Row;

#[async_trait]
impl SettingsStore for SqliteDatabase {
    async fn get_settings(&self) -> DomainResult<AppSettingsDto> {
        let row = sqlx::query("SELECT value_json FROM app_settings WHERE key = 'app_settings'")
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_err)?;

        match row {
            None => Ok(AppSettingsDto {
                ffmpeg_custom_path: None,
                ffprobe_custom_path: None,
            }),
            Some(r) => {
                let json: String = r.try_get("value_json").map_err(map_sqlx_err)?;
                serde_json::from_str(&json).map_err(map_serde_err)
            }
        }
    }

    async fn save_settings(&self, settings: &AppSettingsDto) -> DomainResult<()> {
        let json = serde_json::to_string(settings).map_err(map_serde_err)?;
        sqlx::query(
            r#"
            INSERT INTO app_settings (key, value_json, updated_at)
            VALUES ('app_settings', ?, ?)
            ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(json)
        .bind(Timestamp::now().to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_err)?;
        Ok(())
    }
}
