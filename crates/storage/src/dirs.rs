use djcs_domain::{DomainError, DomainResult};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppDirectories {
    pub data_root: PathBuf,
    pub projects_dir: PathBuf,
    pub temp_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub themes_dir: PathBuf,
    pub database_path: PathBuf,
}

impl AppDirectories {
    pub fn from_root(data_root: impl Into<PathBuf>, themes_dir: impl Into<PathBuf>) -> Self {
        let root = data_root.into();
        Self {
            projects_dir: root.join("projects"),
            temp_dir: root.join("temp"),
            backups_dir: root.join("backups"),
            database_path: root.join("dj-content-studio.sqlite3"),
            data_root: root,
            themes_dir: themes_dir.into(),
        }
    }

    pub async fn ensure_created(&self) -> DomainResult<()> {
        for dir in [
            &self.data_root,
            &self.projects_dir,
            &self.temp_dir,
            &self.backups_dir,
        ] {
            tokio::fs::create_dir_all(dir).await.map_err(|err| {
                DomainError::internal(format!(
                    "Failed to initialize storage directory '{}': {err}",
                    dir.display()
                ))
            })?;
        }
        Ok(())
    }
}
