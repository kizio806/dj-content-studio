#![allow(clippy::unwrap_used, clippy::expect_used)]

use djcs_domain::DomainErrorCode;
use djcs_storage::{atomic_copy_file, resolve_safe_path};
use proptest::prelude::*;
use tempfile::TempDir;

#[test]
fn rejects_traversal_nul_absolute_and_empty_paths() {
    let tmp = TempDir::new().unwrap();
    let base = tmp.path();

    for bad in [
        "",
        "/",
        "\\windows\\system32",
        "../outside.mp4",
        "source/../../escape.wav",
        "source/bad\0name.mp4",
        ".",
        "./",
    ] {
        let err = resolve_safe_path(base, bad).unwrap_err();
        assert_eq!(
            err.code,
            DomainErrorCode::PathTraversalError,
            "Expected path traversal rejection for '{bad}'"
        );
    }

    let ok = resolve_safe_path(base, "source/DJ Set #1 (Final).mp4").unwrap();
    assert_eq!(ok, base.join("source/DJ Set #1 (Final).mp4"));
}

#[cfg(unix)]
#[test]
fn blocks_symlink_pointing_outside_managed_base_dir() {
    let outside = TempDir::new().unwrap();
    let secret = outside.path().join("secret.txt");
    std::fs::write(&secret, b"sensitive").unwrap();

    let managed = TempDir::new().unwrap();
    let link_path = managed.path().join("escape_link");
    std::os::unix::fs::symlink(outside.path(), &link_path).unwrap();

    let err = resolve_safe_path(managed.path(), "escape_link/secret.txt").unwrap_err();
    assert_eq!(err.code, DomainErrorCode::PathTraversalError);

    let direct_err = resolve_safe_path(managed.path(), "escape_link").unwrap_err();
    assert_eq!(direct_err.code, DomainErrorCode::PathTraversalError);
}

#[tokio::test]
async fn atomic_copy_preserves_source_and_replaces_existing_destination() {
    let tmp = TempDir::new().unwrap();
    let src = tmp.path().join("orig.bin");
    let dest = tmp.path().join("nested/out.bin");

    std::fs::write(&src, b"version-1").unwrap();
    atomic_copy_file(&src, &dest).await.unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), b"version-1");

    std::fs::write(&src, b"version-2").unwrap();
    atomic_copy_file(&src, &dest).await.unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), b"version-2");
    assert_eq!(std::fs::read(&src).unwrap(), b"version-2");
}

#[tokio::test]
async fn concurrent_atomic_copies_with_special_characters_never_produce_torn_output() {
    let tmp = TempDir::new().unwrap();
    let (src_a_name, src_b_name, dest_rel) = if cfg!(windows) {
        (
            "src #A &.bin",
            "src #B Łukasz &.bin",
            "out #target &/render #1 &.bin",
        )
    } else {
        (
            "src #A?.bin",
            "src #B Łukasz?.bin",
            "out #target?/render #1?.bin",
        )
    };
    let src_a = tmp.path().join(src_a_name);
    let src_b = tmp.path().join(src_b_name);
    let dest = tmp.path().join(dest_rel);

    let payload_a = vec![b'A'; 64 * 1024];
    let payload_b = vec![b'B'; 64 * 1024];
    std::fs::write(&src_a, &payload_a).unwrap();
    std::fs::write(&src_b, &payload_b).unwrap();

    let (res_a, res_b) = tokio::join!(
        atomic_copy_file(&src_a, &dest),
        atomic_copy_file(&src_b, &dest)
    );
    assert!(res_a.is_ok() || res_b.is_ok());

    let final_bytes = std::fs::read(&dest).unwrap();
    assert!(final_bytes == payload_a || final_bytes == payload_b);
}

#[cfg(windows)]
#[tokio::test]
async fn windows_atomic_copy_preserves_existing_destination_when_target_is_locked_or_readonly() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmp = TempDir::new().unwrap();
    let src = tmp.path().join("replacement.bin");
    let locked_dest = tmp.path().join("locked.bin");
    std::fs::write(&src, b"new-content").unwrap();
    std::fs::write(&locked_dest, b"original-protected").unwrap();

    // Hold an exclusive lock without FILE_SHARE_DELETE / FILE_SHARE_WRITE (share_mode = 0)
    let _lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&locked_dest)
        .unwrap();

    let locked_err = atomic_copy_file(&src, &locked_dest).await.unwrap_err();
    assert!(!locked_err.message.is_empty());
    drop(_lock);
    assert_eq!(std::fs::read(&locked_dest).unwrap(), b"original-protected");

    // Read-only destination must fail safely, keep original bytes, and leave no orphan temp/bak files
    let ro_dir = tmp.path().join("ro-dir");
    std::fs::create_dir_all(&ro_dir).unwrap();
    let ro_dest = ro_dir.join("readonly.bin");
    std::fs::write(&ro_dest, b"original-readonly").unwrap();
    let mut perms = std::fs::metadata(&ro_dest).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&ro_dest, perms).unwrap();

    let ro_err = atomic_copy_file(&src, &ro_dest).await.unwrap_err();
    assert!(ro_err.message.contains("read-only"));
    assert_eq!(std::fs::read(&ro_dest).unwrap(), b"original-readonly");
    assert_eq!(std::fs::read_dir(&ro_dir).unwrap().count(), 1);

    let mut writable = std::fs::metadata(&ro_dest).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    writable.set_readonly(false);
    std::fs::set_permissions(&ro_dest, writable).unwrap();
}

proptest! {
    #[test]
    fn any_parent_traversal_segment_is_rejected(
        prefix in "[a-z0-9_]{0,12}",
        suffix in "[a-z0-9_.]{0,12}",
    ) {
        let tmp = TempDir::new().unwrap();
        let raw = if prefix.is_empty() {
            format!("../{suffix}")
        } else {
            format!("{prefix}/../../{suffix}")
        };
        let err = resolve_safe_path(tmp.path(), &raw).unwrap_err();
        prop_assert_eq!(err.code, DomainErrorCode::PathTraversalError);
    }
}

#[tokio::test]
async fn remove_file_if_exists_deletes_contained_file_and_blocks_traversal() {
    use djcs_application::ProjectStorage;
    use djcs_domain::ProjectId;
    use djcs_storage::{AppDirectories, LocalProjectStorage};

    let tmp = TempDir::new().unwrap();
    let dirs = AppDirectories::from_root(tmp.path().join("data"), tmp.path().join("themes"));
    dirs.ensure_created().await.unwrap();
    let storage = LocalProjectStorage::new(dirs);
    let pid = ProjectId::new();

    let src = tmp.path().join("cam.mov");
    tokio::fs::write(&src, b"mov-bytes").await.unwrap();
    let stored = storage
        .import_source_file(pid, &src, "source/camera.mov")
        .await
        .unwrap();
    assert!(stored.exists());

    storage
        .remove_file_if_exists(pid, "source/camera.mov")
        .await
        .unwrap();
    assert!(!stored.exists());

    // Idempotent when file is already absent
    storage
        .remove_file_if_exists(pid, "source/camera.mov")
        .await
        .unwrap();

    // Traversal must be rejected
    let traversal = storage
        .remove_file_if_exists(pid, "../escape.mov")
        .await
        .unwrap_err();
    assert_eq!(traversal.code, DomainErrorCode::PathTraversalError);
}

#[cfg(unix)]
#[tokio::test]
async fn load_theme_rejects_symlinked_theme_dir_consistently_with_list_themes() {
    use djcs_domain::ThemeId;
    use djcs_storage::{AppDirectories, LocalProjectStorage};
    use djcs_templates::ThemeRepository;
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let themes_dir = tmp.path().join("themes");
    let real_theme = themes_dir.join("real");
    tokio::fs::create_dir_all(&real_theme).await.unwrap();
    tokio::fs::write(
        real_theme.join("theme.json"),
        r##"{"id":"real","name":"Real","brandLabel":"DJ","palette":{"background":"#000000","surface":"#111111","textPrimary":"#ffffff","textSecondary":"#aaaaaa","accent":"#ffffff","border":"#222222"},"typography":{"fontFamily":"sans-serif","titleWeight":700,"labelWeight":500}}"##,
    )
    .await
    .unwrap();

    symlink(&real_theme, themes_dir.join("alias")).unwrap();

    let dirs = AppDirectories::from_root(tmp.path().join("data"), &themes_dir);
    let storage = LocalProjectStorage::new(dirs);

    let listed = storage.list_themes().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "real");

    let alias_id = ThemeId::parse("alias").unwrap();
    let err = storage.load_theme(&alias_id).await.unwrap_err();
    assert_eq!(err.code, DomainErrorCode::PathTraversalError);
}
