use djcs_domain::{DomainError, DomainResult};
use djcs_storage::replace_file_safely;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SqliteDatabase {
    pub(crate) pool: SqlitePool,
}

impl SqliteDatabase {
    pub async fn open(db_path: &Path) -> DomainResult<Self> {
        if let Some(parent) = db_path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|err| {
                DomainError::internal(format!("Failed to create database directory: {err}"))
            })?;
        }

        let options = SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(std::time::Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|err| {
                DomainError::internal(format!("Failed to open SQLite database: {err}"))
            })?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|err| {
                DomainError::internal(format!("SQLite schema migration failed: {err}"))
            })?;

        Ok(Self { pool })
    }

    #[must_use]
    pub const fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub async fn backup_to(&self, backup_file_path: &Path) -> DomainResult<()> {
        let parent = backup_file_path.parent().ok_or_else(|| {
            DomainError::internal("Backup path must include a parent directory".to_string())
        })?;
        tokio::fs::create_dir_all(parent).await.map_err(|err| {
            DomainError::internal(format!("Failed to create backup directory: {err}"))
        })?;

        let tmp_name = format!(
            ".{}.{}.tmp",
            backup_file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("backup"),
            uuid::Uuid::new_v4()
        );
        let tmp_backup = parent.join(tmp_name);

        if let Err(err) = sqlx::query("VACUUM INTO ?")
            .bind(tmp_backup.to_string_lossy().as_ref())
            .execute(&self.pool)
            .await
        {
            let _ = tokio::fs::remove_file(&tmp_backup).await;
            return Err(DomainError::internal(format!(
                "SQLite backup failed: {err}"
            )));
        }

        replace_file_safely(&tmp_backup, backup_file_path).await?;
        Ok(())
    }
}
