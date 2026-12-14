use crate::state::AppState;
use djcs_storage::AppDirectories;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tracing::{info, warn};

pub fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();
}

pub fn resolve_app_directories(app: &AppHandle) -> Result<AppDirectories, String> {
    let data_root = if let Some(override_dir) = std::env::var_os("DJCS_DATA_DIR") {
        PathBuf::from(override_dir)
    } else {
        app.path()
            .app_data_dir()
            .map_err(|e| format!("Failed resolving app data dir: {e}"))?
    };

    let themes_dir = resolve_themes_directory(app, &data_root)?;
    Ok(AppDirectories::from_root(data_root, themes_dir))
}

const RETIRED_THEME_IDS: &[&str] = &["dj-kizio"];

fn resolve_themes_directory(app: &AppHandle, data_root: &Path) -> Result<PathBuf, String> {
    let target_themes_dir = data_root.join("themes");
    std::fs::create_dir_all(&target_themes_dir)
        .map_err(|e| format!("Failed creating user themes directory: {e}"))?;
    remove_retired_themes(&target_themes_dir);

    // Sync bundled or repository default themes into `target_themes_dir` without overwriting custom edits
    let mut seed_candidates = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        seed_candidates.push(res_dir.join("themes"));
    }
    if let Some(repo_themes) = find_dev_themes_dir() {
        seed_candidates.push(repo_themes);
    }

    for candidate in seed_candidates {
        if candidate.is_dir() {
            seed_missing_themes(&candidate, &target_themes_dir);
            break;
        }
    }

    Ok(target_themes_dir)
}

fn find_dev_themes_dir() -> Option<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for ancestor in manifest_dir.ancestors() {
        let candidate = ancestor.join("themes");
        if candidate.join("default").join("theme.json").is_file() {
            return Some(candidate);
        }
    }
    None
}

fn remove_retired_themes(dst_root: &Path) {
    for theme_id in RETIRED_THEME_IDS {
        let retired_dir = dst_root.join(theme_id);
        if retired_dir.exists() {
            let _ = std::fs::remove_dir_all(&retired_dir);
        }
    }
}

fn seed_missing_themes(src_root: &Path, dst_root: &Path) {
    let Ok(entries) = std::fs::read_dir(src_root) else {
        return;
    };
    for entry in entries.flatten() {
        let Some(dir_name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if RETIRED_THEME_IDS.contains(&dir_name.as_str()) {
            continue;
        }
        let src_theme_json = entry.path().join("theme.json");
        if !src_theme_json.is_file() {
            continue;
        }
        let dst_dir = dst_root.join(&dir_name);
        let dst_theme_json = dst_dir.join("theme.json");
        if dst_theme_json.exists() {
            continue;
        }
        if std::fs::create_dir_all(&dst_dir).is_ok() {
            let _ = std::fs::copy(&src_theme_json, &dst_theme_json);
        }
    }
}

pub async fn run_startup_recovery(state: &AppState) {
    match state.app.recover_interrupted_jobs().await {
        Ok(0) => info!("Startup recovery check passed: no interrupted jobs"),
        Ok(count) => warn!(
            recovered_jobs = count,
            "Recovered interrupted render jobs from previous session"
        ),
        Err(err) => warn!(error = %err, "Startup recovery check failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn seed_missing_themes_skips_retired_dj_kizio_and_removes_stale_copy() {
        let tmp = TempDir::new().unwrap();
        let src = tmp.path().join("src_themes");
        let dst = tmp.path().join("dst_themes");
        std::fs::create_dir_all(src.join("default")).unwrap();
        std::fs::create_dir_all(src.join("dj-kizio")).unwrap();
        std::fs::write(src.join("default").join("theme.json"), "{}").unwrap();
        std::fs::write(src.join("dj-kizio").join("theme.json"), "{}").unwrap();

        std::fs::create_dir_all(dst.join("dj-kizio")).unwrap();
        std::fs::write(dst.join("dj-kizio").join("theme.json"), "{}").unwrap();

        remove_retired_themes(&dst);
        seed_missing_themes(&src, &dst);

        assert!(dst.join("default").join("theme.json").is_file());
        assert!(!dst.join("dj-kizio").exists());
    }
}
