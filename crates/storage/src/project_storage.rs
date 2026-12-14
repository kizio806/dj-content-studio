use crate::dirs::AppDirectories;
use crate::paths::{atomic_copy_file, resolve_safe_path};
use async_trait::async_trait;
use djcs_application::ProjectStorage;
use djcs_domain::{DomainError, DomainResult, ProjectId, RenderJobId, ThemeId};
use djcs_templates::{ThemeConfig, ThemeRepository};
use std::path::{Path, PathBuf};
use tokio::io::AsyncReadExt;

#[derive(Debug, Clone)]
pub struct LocalProjectStorage {
    dirs: AppDirectories,
}

impl LocalProjectStorage {
    #[must_use]
    pub const fn new(dirs: AppDirectories) -> Self {
        Self { dirs }
    }

    #[must_use]
    pub const fn dirs(&self) -> &AppDirectories {
        &self.dirs
    }
}

#[async_trait]
impl ProjectStorage for LocalProjectStorage {
    fn project_dir(&self, project_id: ProjectId) -> DomainResult<PathBuf> {
        let id_str = project_id.to_string();
        resolve_safe_path(&self.dirs.projects_dir, &id_str)
    }

    fn resolve_project_relative(
        &self,
        project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<PathBuf> {
        let project_dir = self.project_dir(project_id)?;
        resolve_safe_path(&project_dir, relative_path)
    }

    async fn read_header_bytes(&self, source_path: &Path, count: usize) -> DomainResult<Vec<u8>> {
        let mut file = tokio::fs::File::open(source_path).await.map_err(|err| {
            DomainError::not_found(format!(
                "Cannot open file '{}': {err}",
                source_path.display()
            ))
        })?;
        let mut buf = vec![0_u8; count];
        let read = file
            .read(&mut buf)
            .await
            .map_err(|err| DomainError::validation(format!("Failed reading file header: {err}")))?;
        buf.truncate(read);
        Ok(buf)
    }

    async fn file_size(&self, source_path: &Path) -> DomainResult<u64> {
        let meta = tokio::fs::metadata(source_path).await.map_err(|err| {
            DomainError::not_found(format!(
                "File '{}' is unavailable: {err}",
                source_path.display()
            ))
        })?;
        if !meta.is_file() {
            return Err(DomainError::validation(
                "Selected path is not a regular file",
            ));
        }
        Ok(meta.len())
    }

    async fn import_source_file(
        &self,
        project_id: ProjectId,
        source_path: &Path,
        relative_path: &str,
    ) -> DomainResult<PathBuf> {
        let dest = self.resolve_project_relative(project_id, relative_path)?;
        atomic_copy_file(source_path, &dest).await?;
        Ok(dest)
    }

    async fn export_file(&self, source_path: &Path, dest_path: &Path) -> DomainResult<()> {
        atomic_copy_file(source_path, dest_path).await
    }

    async fn create_render_temp_dir(&self, job_id: RenderJobId) -> DomainResult<PathBuf> {
        let dir = self.dirs.temp_dir.join(format!("render-{job_id}"));
        tokio::fs::create_dir_all(&dir).await.map_err(|err| {
            DomainError::internal(format!("Failed to create temp render dir: {err}"))
        })?;
        Ok(dir)
    }

    async fn remove_dir_if_exists(&self, dir: &Path) -> DomainResult<()> {
        if dir.exists() {
            tokio::fs::remove_dir_all(dir).await.map_err(|err| {
                DomainError::internal(format!(
                    "Failed to remove temporary directory '{}': {err}",
                    dir.display()
                ))
            })?;
        }
        Ok(())
    }

    async fn remove_file_if_exists(
        &self,
        project_id: ProjectId,
        relative_path: &str,
    ) -> DomainResult<()> {
        let target = self.resolve_project_relative(project_id, relative_path)?;
        match tokio::fs::remove_file(&target).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(DomainError::internal(format!(
                "Failed to remove obsolete project file '{}': {err}",
                target.display()
            ))),
        }
    }
}

#[async_trait]
impl ThemeRepository for LocalProjectStorage {
    async fn load_theme(&self, theme_id: &ThemeId) -> DomainResult<ThemeConfig> {
        let theme_dir_path = resolve_safe_path(&self.dirs.themes_dir, theme_id.as_str())?;
        if let Ok(meta) = tokio::fs::symlink_metadata(&theme_dir_path).await {
            if meta.file_type().is_symlink() {
                return Err(DomainError::path_traversal(
                    "Theme directory must not be a symlink",
                ));
            }
        }
        let theme_rel = format!("{}/theme.json", theme_id.as_str());
        let theme_path = resolve_safe_path(&self.dirs.themes_dir, &theme_rel)?;
        if let Ok(meta) = tokio::fs::symlink_metadata(&theme_path).await {
            if meta.file_type().is_symlink() {
                return Err(DomainError::path_traversal(
                    "Theme config file must not be a symlink",
                ));
            }
        }
        let raw = tokio::fs::read_to_string(&theme_path).await.map_err(|_| {
            DomainError::not_found(format!("Theme '{}' not found", theme_id.as_str()))
        })?;
        let parsed: ThemeConfig = serde_json::from_str(&raw).map_err(|err| {
            DomainError::validation(format!(
                "Theme '{}' contains invalid JSON: {err}",
                theme_id.as_str()
            ))
        })?;
        parsed.validate()?;
        Ok(parsed)
    }

    async fn list_themes(&self) -> DomainResult<Vec<ThemeConfig>> {
        let mut entries = match tokio::fs::read_dir(&self.dirs.themes_dir).await {
            Ok(rd) => rd,
            Err(_) => return Ok(Vec::new()),
        };

        let mut themes = Vec::new();
        while let Ok(Some(entry)) = entries.next_entry().await {
            let Ok(ft) = entry.file_type().await else {
                continue;
            };
            if !ft.is_dir() {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let Ok(id) = ThemeId::parse(&name) else {
                continue;
            };
            if let Ok(theme) = self.load_theme(&id).await {
                themes.push(theme);
            }
        }
        themes.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(themes)
    }
}
