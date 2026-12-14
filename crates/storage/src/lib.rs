#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod dirs;
mod paths;
mod project_storage;

pub use dirs::AppDirectories;
pub use paths::{
    atomic_copy_file, replace_file_safely, replace_file_safely_sync, resolve_safe_path,
};
pub use project_storage::LocalProjectStorage;

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_application::ProjectStorage;
    use djcs_domain::ProjectId;
    use djcs_templates::ThemeRepository;
    use std::path::PathBuf;
    use tempfile::TempDir;

    #[test]
    fn resolves_safe_paths_and_blocks_traversal_and_symlinks() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path().join("base");
        std::fs::create_dir_all(&base).unwrap();

        let ok = resolve_safe_path(&base, "source/camera.mp4").unwrap();
        assert_eq!(ok, base.join("source").join("camera.mp4"));

        assert!(resolve_safe_path(&base, "../secret.txt").is_err());
        assert!(resolve_safe_path(&base, "source/../../secret.txt").is_err());
        assert!(resolve_safe_path(&base, "/etc/passwd").is_err());
        assert!(resolve_safe_path(&base, r"\Windows\System32").is_err());
        assert_eq!(
            resolve_safe_path(&base, "foo/../bar").unwrap_err().code,
            djcs_domain::DomainErrorCode::PathTraversalError
        );

        #[cfg(unix)]
        {
            let outside = tmp.path().join("outside");
            std::fs::create_dir_all(&outside).unwrap();
            let symlink_dir = base.join("escape");
            std::os::unix::fs::symlink(&outside, &symlink_dir).unwrap();
            let err = resolve_safe_path(&base, "escape/stolen.txt").unwrap_err();
            assert_eq!(err.code, djcs_domain::DomainErrorCode::PathTraversalError);
        }
    }

    #[tokio::test]
    async fn atomic_copy_preserves_unicode_and_spaces_without_modifying_source() {
        let tmp = TempDir::new().unwrap();
        let dirs = AppDirectories::from_root(tmp.path().join("data"), tmp.path().join("themes"));
        dirs.ensure_created().await.unwrap();
        let storage = LocalProjectStorage::new(dirs);

        let src = tmp.path().join("DJ Set 🎧 Łukasz.wav");
        tokio::fs::write(&src, b"RIFF\x24\x00\x00\x00WAVEfmt ")
            .await
            .unwrap();

        let id = ProjectId::new();
        let dest = storage
            .import_source_file(id, &src, "source/master.wav")
            .await
            .unwrap();
        assert_eq!(
            tokio::fs::read(&dest).await.unwrap(),
            tokio::fs::read(&src).await.unwrap()
        );
    }

    #[tokio::test]
    async fn loads_real_repository_themes() {
        let themes_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("themes");
        let tmp = TempDir::new().unwrap();
        let storage = LocalProjectStorage::new(AppDirectories::from_root(tmp.path(), themes_root));
        let themes = storage.list_themes().await.unwrap();
        assert!(themes.iter().any(|t| t.id == "default"));
        assert!(!themes.iter().any(|t| t.id == "dj-kizio"));
    }
}
