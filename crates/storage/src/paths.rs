use djcs_domain::{DomainError, DomainResult};
use std::path::{Component, Path, PathBuf};
use tokio::io::AsyncWriteExt;

/// Resolves relative path segments inside `base_dir`, blocking absolute/rooted paths,
/// `..` components, NUL bytes, and symlinks pointing outside `base_dir`.
pub fn resolve_safe_path(base_dir: &Path, relative_path: &str) -> DomainResult<PathBuf> {
    if relative_path.is_empty() {
        return Err(DomainError::path_traversal(
            "Relative path must not be empty",
        ));
    }
    if relative_path.starts_with('/') || relative_path.starts_with('\\') {
        return Err(DomainError::path_traversal(
            "Absolute or rooted relative paths are forbidden",
        ));
    }
    if Path::new(relative_path).is_absolute() {
        return Err(DomainError::path_traversal(
            "Absolute paths cannot be used as relative workspace paths",
        ));
    }

    let mut clean = PathBuf::new();
    for segment in relative_path.split(['/', '\\']) {
        if segment.is_empty() {
            continue;
        }
        if segment.contains('\0') {
            return Err(DomainError::path_traversal("Path contains NUL byte"));
        }
        let seg_path = Path::new(segment);
        for comp in seg_path.components() {
            match comp {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(DomainError::path_traversal(
                        "Path escapes managed directory boundary",
                    ));
                }
            }
        }
    }

    if clean.as_os_str().is_empty() {
        return Err(DomainError::path_traversal(
            "Resolved relative path cannot be empty",
        ));
    }

    let candidate = base_dir.join(&clean);
    verify_ancestor_containment(base_dir, &candidate)?;
    Ok(candidate)
}

fn verify_ancestor_containment(base_dir: &Path, target: &Path) -> DomainResult<()> {
    let base_canonical = if base_dir.exists() {
        std::fs::canonicalize(base_dir).map_err(|err| {
            DomainError::internal(format!("Failed to canonicalize base directory: {err}"))
        })?
    } else {
        base_dir.to_path_buf()
    };

    let mut existing = target.to_path_buf();
    while !existing.exists() {
        if !existing.pop() {
            break;
        }
    }

    if existing.exists() {
        let existing_canonical = std::fs::canonicalize(&existing).map_err(|err| {
            DomainError::internal(format!("Failed to canonicalize target ancestor: {err}"))
        })?;
        // Ensure either existing ancestor is inside base_canonical or is a parent of base_canonical
        // when base_dir itself does not exist yet
        if base_dir.exists()
            && existing_canonical.starts_with(&base_canonical).eq(&false)
            && !base_canonical.starts_with(&existing_canonical)
        {
            return Err(DomainError::path_traversal(
                "Symlink target resolves outside allowed storage root",
            ));
        }
        // If symlink already exists directly inside base_dir pointing outside, reject explicitly
        if base_dir.exists()
            && existing_canonical != base_canonical
            && !existing_canonical.starts_with(&base_canonical)
            && existing.starts_with(base_dir)
        {
            return Err(DomainError::path_traversal(
                "Target resolves via symlink outside allowed base directory",
            ));
        }
    }

    Ok(())
}

pub async fn atomic_copy_file(source: &Path, dest: &Path) -> DomainResult<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| DomainError::internal("Destination path must have a parent directory"))?;
    tokio::fs::create_dir_all(parent).await.map_err(|err| {
        DomainError::internal(format!("Failed to create destination directory: {err}"))
    })?;

    let tmp_name = format!(
        ".{}.{}.tmp",
        dest.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("artifact"),
        uuid::Uuid::new_v4()
    );
    let tmp_path = parent.join(tmp_name);

    let copy_result: DomainResult<()> = async {
        let mut src_file = tokio::fs::File::open(source).await.map_err(|err| {
            DomainError::not_found(format!(
                "Cannot open source file '{}': {err}",
                source.display()
            ))
        })?;
        let mut tmp_file = tokio::fs::File::create(&tmp_path).await.map_err(|err| {
            DomainError::internal(format!("Failed to create temporary copy file: {err}"))
        })?;
        tokio::io::copy(&mut src_file, &mut tmp_file)
            .await
            .map_err(|err| DomainError::internal(format!("Failed while streaming copy: {err}")))?;
        tmp_file.flush().await.map_err(|err| {
            DomainError::internal(format!("Failed to flush temporary copy: {err}"))
        })?;
        drop(tmp_file);
        Ok(())
    }
    .await;

    if let Err(err) = copy_result {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(err);
    }

    replace_file_safely(&tmp_path, dest).await
}

/// Safely moves `tmp_path` onto `dest` without deleting an existing destination prior to a
/// successful replacement.
pub async fn replace_file_safely(tmp_path: &Path, dest: &Path) -> DomainResult<()> {
    let tmp = tmp_path.to_path_buf();
    let target = dest.to_path_buf();
    tokio::task::spawn_blocking(move || replace_file_safely_sync(&tmp, &target))
        .await
        .map_err(|err| DomainError::internal(format!("Atomic file replace worker failed: {err}")))?
}

/// Synchronous companion to [`replace_file_safely`] for blocking image/file writers.
pub fn replace_file_safely_sync(tmp_path: &Path, dest: &Path) -> DomainResult<()> {
    replace_file_with_ops(
        tmp_path,
        dest,
        |src, dst| std::fs::rename(src, dst),
        |p| std::fs::remove_file(p),
    )
}

fn replace_file_with_ops<R, D>(
    tmp_path: &Path,
    dest: &Path,
    mut rename_fn: R,
    mut remove_fn: D,
) -> DomainResult<()>
where
    R: FnMut(&Path, &Path) -> std::io::Result<()>,
    D: FnMut(&Path) -> std::io::Result<()>,
{
    match rename_fn(tmp_path, dest) {
        Ok(()) => Ok(()),
        Err(first_err) => {
            #[cfg(windows)]
            let err =
                match retry_transient_windows_rename(tmp_path, dest, &mut rename_fn, first_err) {
                    Ok(()) => return Ok(()),
                    Err(e) => e,
                };
            #[cfg(not(windows))]
            let err = first_err;

            if cfg!(windows) && dest.exists() {
                if std::fs::metadata(dest).is_ok_and(|meta| meta.permissions().readonly()) {
                    let _ = remove_fn(tmp_path);
                    return Err(DomainError::internal(format!(
                        "Cannot overwrite read-only destination '{}' (original preserved intact): {err}",
                        dest.display()
                    )));
                }
                return backup_swap_replace(tmp_path, dest, &mut rename_fn, &mut remove_fn, &err);
            }

            let _ = remove_fn(tmp_path);
            Err(DomainError::internal(format!(
                "Failed to finalize atomic file write: {err}"
            )))
        }
    }
}

#[cfg(windows)]
fn is_transient_windows_lock(err: &std::io::Error) -> bool {
    err.kind() == std::io::ErrorKind::PermissionDenied
        || matches!(err.raw_os_error(), Some(32 | 33))
}

#[cfg(windows)]
fn retry_transient_windows_rename<R>(
    tmp_path: &Path,
    dest: &Path,
    rename_fn: &mut R,
    mut last_err: std::io::Error,
) -> std::io::Result<()>
where
    R: FnMut(&Path, &Path) -> std::io::Result<()>,
{
    for delay_ms in [10_u64, 25, 50] {
        if !is_transient_windows_lock(&last_err) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        match rename_fn(tmp_path, dest) {
            Ok(()) => return Ok(()),
            Err(next_err) => last_err = next_err,
        }
    }
    Err(last_err)
}

fn backup_swap_replace<R, D>(
    tmp_path: &Path,
    dest: &Path,
    rename_fn: &mut R,
    remove_fn: &mut D,
    direct_err: &std::io::Error,
) -> DomainResult<()>
where
    R: FnMut(&Path, &Path) -> std::io::Result<()>,
    D: FnMut(&Path) -> std::io::Result<()>,
{
    let parent = dest
        .parent()
        .ok_or_else(|| DomainError::internal("Destination path must have a parent directory"))?;
    let backup_path = parent.join(format!(
        ".{}.{}.bak",
        dest.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("artifact"),
        uuid::Uuid::new_v4()
    ));

    if let Err(backup_err) = rename_fn(dest, &backup_path) {
        let _ = remove_fn(tmp_path);
        return Err(DomainError::internal(format!(
            "Failed to replace existing file '{}' (original preserved intact): rename error={direct_err}; backup error={backup_err}",
            dest.display()
        )));
    }

    match rename_fn(tmp_path, dest) {
        Ok(()) => {
            let _ = remove_fn(&backup_path);
            Ok(())
        }
        Err(swap_err) => {
            let rollback_ok = rename_fn(&backup_path, dest).is_ok();
            let _ = remove_fn(tmp_path);
            if rollback_ok {
                Err(DomainError::internal(format!(
                    "Failed to commit replacement for '{}' (original file restored): {swap_err}",
                    dest.display()
                )))
            } else {
                Err(DomainError::internal(format!(
                    "Failed to commit replacement for '{}' ({swap_err}); previous contents preserved at '{}'",
                    dest.display(),
                    backup_path.display()
                )))
            }
        }
    }
}

#[cfg(test)]
mod backup_swap_tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn backup_swap_succeeds_and_removes_backup_when_direct_rename_falls_back() {
        let tmp = TempDir::new().unwrap();
        let temp_file = tmp.path().join(".new.tmp");
        let dest_file = tmp.path().join("target.bin");
        std::fs::write(&temp_file, b"new-bytes").unwrap();
        std::fs::write(&dest_file, b"old-bytes").unwrap();

        let direct_err = std::io::Error::new(std::io::ErrorKind::AlreadyExists, "simulated");
        backup_swap_replace(
            &temp_file,
            &dest_file,
            &mut |s, d| std::fs::rename(s, d),
            &mut |p| std::fs::remove_file(p),
            &direct_err,
        )
        .unwrap();

        assert_eq!(std::fs::read(&dest_file).unwrap(), b"new-bytes");
        assert!(!temp_file.exists());
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn backup_swap_preserves_existing_dest_when_staging_backup_fails() {
        let tmp = TempDir::new().unwrap();
        let temp_file = tmp.path().join(".new.tmp");
        let dest_file = tmp.path().join("target.bin");
        std::fs::write(&temp_file, b"new-bytes").unwrap();
        std::fs::write(&dest_file, b"old-bytes").unwrap();

        let direct_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "locked");
        let err = backup_swap_replace(
            &temp_file,
            &dest_file,
            &mut |_src, _dst| {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "busy",
                ))
            },
            &mut |p| std::fs::remove_file(p),
            &direct_err,
        )
        .unwrap_err();

        assert!(err.message.contains("original preserved intact"));
        assert_eq!(std::fs::read(&dest_file).unwrap(), b"old-bytes");
        assert!(!temp_file.exists());
    }

    #[test]
    fn backup_swap_rolls_back_original_dest_when_final_rename_fails() {
        let tmp = TempDir::new().unwrap();
        let temp_file = tmp.path().join(".new.tmp");
        let dest_file = tmp.path().join("target.bin");
        std::fs::write(&temp_file, b"new-bytes").unwrap();
        std::fs::write(&dest_file, b"old-bytes").unwrap();

        let direct_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "busy");
        let mut step = 0_u8;
        let err = backup_swap_replace(
            &temp_file,
            &dest_file,
            &mut |src, dst| {
                step += 1;
                if step == 2 {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "fail second rename",
                    ))
                } else {
                    std::fs::rename(src, dst)
                }
            },
            &mut |p| std::fs::remove_file(p),
            &direct_err,
        )
        .unwrap_err();

        assert!(err.message.contains("original file restored"));
        assert_eq!(std::fs::read(&dest_file).unwrap(), b"old-bytes");
        assert!(!temp_file.exists());
    }

    #[test]
    fn backup_swap_preserves_backup_file_if_both_swap_and_rollback_fail() {
        let tmp = TempDir::new().unwrap();
        let temp_file = tmp.path().join(".new.tmp");
        let dest_file = tmp.path().join("target.bin");
        std::fs::write(&temp_file, b"new-bytes").unwrap();
        std::fs::write(&dest_file, b"old-bytes").unwrap();

        let direct_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "busy");
        let mut step = 0_u8;
        let err = backup_swap_replace(
            &temp_file,
            &dest_file,
            &mut |src, dst| {
                step += 1;
                if step == 1 {
                    std::fs::rename(src, dst)
                } else {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "fail swap and rollback",
                    ))
                }
            },
            &mut |p| std::fs::remove_file(p),
            &direct_err,
        )
        .unwrap_err();

        assert!(err.message.contains("previous contents preserved at"));
        assert!(!temp_file.exists());
        let remaining: Vec<_> = std::fs::read_dir(tmp.path())
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(remaining.len(), 1);
        assert_eq!(std::fs::read(remaining[0].path()).unwrap(), b"old-bytes");
    }

    #[test]
    fn backup_swap_succeeds_even_if_backup_cleanup_fails() {
        let tmp = TempDir::new().unwrap();
        let (tmp_name, dest_name) = if cfg!(windows) {
            (".new #set &.tmp", "target #set & Łukasz.bin")
        } else {
            (".new #set?.tmp", "target #set? Łukasz.bin")
        };
        let temp_file = tmp.path().join(tmp_name);
        let dest_file = tmp.path().join(dest_name);
        std::fs::write(&temp_file, b"new-bytes").unwrap();
        std::fs::write(&dest_file, b"old-bytes").unwrap();

        let direct_err = std::io::Error::new(std::io::ErrorKind::AlreadyExists, "simulated");
        backup_swap_replace(
            &temp_file,
            &dest_file,
            &mut |s, d| std::fs::rename(s, d),
            &mut |_p| {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "locked bak",
                ))
            },
            &direct_err,
        )
        .unwrap();

        assert_eq!(std::fs::read(&dest_file).unwrap(), b"new-bytes");
    }
}
