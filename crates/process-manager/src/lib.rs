#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use djcs_domain::{DomainError, DomainResult};
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

const MAX_STDERR_TAIL_BYTES: usize = 4096;

#[derive(Debug, Clone)]
pub struct ProcessOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr_tail: String,
}

#[derive(Debug, Clone)]
pub struct ProcessRequest {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub working_dir: Option<PathBuf>,
    pub timeout: Duration,
}

pub type LineCallback = Arc<dyn Fn(&str) + Send + Sync>;

/// Discovers an executable binary safely across optional explicit path, PATH,
/// and well-known macOS/Windows package installation directories (important when
/// GUI `.app` bundles launch with minimal `PATH`).
#[must_use]
pub fn discover_executable(custom_path: Option<&str>, default_name: &str) -> PathBuf {
    if let Some(custom) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(custom);
    }

    if let Some(found) = search_in_path(default_name) {
        return found;
    }

    #[cfg(target_os = "macos")]
    {
        for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"] {
            let candidate = std::path::Path::new(dir).join(default_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let exe_name = if default_name.ends_with(".exe") {
            default_name.to_string()
        } else {
            format!("{default_name}.exe")
        };
        if let Some(found) = search_in_path(&exe_name) {
            return found;
        }
        for dir in [r"C:\Program Files\ffmpeg\bin", r"C:\ffmpeg\bin"] {
            let candidate = std::path::Path::new(dir).join(&exe_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    PathBuf::from(default_name)
}

fn search_in_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let with_exe = dir.join(format!("{name}.exe"));
            if with_exe.is_file() {
                return Some(with_exe);
            }
        }
    }
    None
}

/// Executes an external binary strictly without shell interpolation (`Command::new`),
/// enforcing timeouts and cancellation cleanly.
pub async fn run_captured(
    request: ProcessRequest,
    cancel_token: CancellationToken,
    on_stdout_line: Option<LineCallback>,
) -> DomainResult<ProcessOutput> {
    let mut cmd = Command::new(&request.program);
    cmd.args(&request.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    if let Some(ref cwd) = request.working_dir {
        cmd.current_dir(cwd);
    }

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    debug!(program = %request.program.display(), "Spawning external subprocess");

    let mut child = cmd.spawn().map_err(|err| {
        DomainError::media_processing(format!(
            "Failed to spawn '{}': {err}",
            request.program.display()
        ))
    })?;

    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| DomainError::internal("Subprocess stdout handle unavailable"))?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| DomainError::internal("Subprocess stderr handle unavailable"))?;

    let stdout_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stdout_pipe).lines();
        let mut collected = String::new();
        while let Ok(Some(line)) = reader.next_line().await {
            if let Some(ref cb) = on_stdout_line {
                cb(&line);
            }
            if collected.len() < 2 * 1024 * 1024 {
                collected.push_str(&line);
                collected.push('\n');
            }
        }
        collected
    });

    let stderr_task = tokio::spawn(async move {
        let mut buf = Vec::new();
        let mut reader = tokio::io::BufReader::new(stderr_pipe);
        let mut chunk = [0_u8; 4096];
        while let Ok(n) = reader.read(&mut chunk).await {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if buf.len() > MAX_STDERR_TAIL_BYTES * 2 {
                let drain_len = buf.len() - MAX_STDERR_TAIL_BYTES;
                buf.drain(..drain_len);
            }
        }
        let start = buf.len().saturating_sub(MAX_STDERR_TAIL_BYTES);
        String::from_utf8_lossy(&buf[start..]).into_owned()
    });

    let wait_res = tokio::select! {
        () = cancel_token.cancelled() => {
            warn!(program = %request.program.display(), "Cancelling active subprocess");
            let _ = child.kill().await;
            let _ = child.wait().await;
            let _ = stdout_task.await;
            let _ = stderr_task.await;
            return Err(DomainError::cancelled("Operation cancelled by user"));
        }
        res = tokio::time::timeout(request.timeout, child.wait()) => {
            match res {
                Ok(wait_result) => wait_result,
                Err(_) => {
                    warn!(program = %request.program.display(), "Subprocess timed out; killing child");
                    let _ = child.kill().await;
                    let _ = child.wait().await;
                    let _ = stdout_task.await;
                    let _ = stderr_task.await;
                    return Err(DomainError::media_processing(format!(
                        "Subprocess '{}' timed out after {:?}",
                        request.program.display(),
                        request.timeout
                    )));
                }
            }
        }
    };

    let status = wait_res
        .map_err(|err| DomainError::media_processing(format!("Subprocess wait error: {err}")))?;
    let stdout = stdout_task.await.unwrap_or_default();
    let stderr_tail = stderr_task.await.unwrap_or_default();
    let exit_code = status.code().unwrap_or(-1);

    if !status.success() {
        return Err(DomainError::media_processing(format!(
            "Process '{}' exited with status {exit_code}",
            request.program.display()
        ))
        .with_details(stderr_tail));
    }

    Ok(ProcessOutput {
        exit_code,
        stdout,
        stderr_tail,
    })
}

pub fn os_args<I, S>(iter: I) -> Vec<OsString>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    iter.into_iter()
        .map(|item| item.as_ref().to_os_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn executes_real_subprocess_safely_and_enforces_cancellation_and_timeout() {
        // Test real ffprobe -version
        let req = ProcessRequest {
            program: discover_executable(None, "ffprobe"),
            args: os_args(["-version"]),
            working_dir: None,
            timeout: Duration::from_secs(5),
        };
        let out = run_captured(req, CancellationToken::new(), None)
            .await
            .unwrap();
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains("ffprobe version"));

        // Test pre-cancelled token
        let token = CancellationToken::new();
        token.cancel();
        let cancelled = run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args(["-version"]),
                working_dir: None,
                timeout: Duration::from_secs(5),
            },
            token,
            None,
        )
        .await
        .unwrap_err();
        assert_eq!(cancelled.code, djcs_domain::DomainErrorCode::Cancelled);

        // Test missing executable
        let missing = run_captured(
            ProcessRequest {
                program: PathBuf::from("/nonexistent/binary/does-not-exist"),
                args: vec![],
                working_dir: None,
                timeout: Duration::from_secs(2),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap_err();
        assert_eq!(
            missing.code,
            djcs_domain::DomainErrorCode::MediaProcessingError
        );

        // Enforce timeout kill cleanly on long-running subprocess (-re enforces real-time 1x pacing)
        let timed_out = run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args([
                    "-re",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=duration=10",
                    "-f",
                    "null",
                    "-",
                ]),
                working_dir: None,
                timeout: Duration::from_millis(80),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap_err();
        assert_eq!(
            timed_out.code,
            djcs_domain::DomainErrorCode::MediaProcessingError
        );
        assert!(timed_out.message.contains("timed out"));

        // Non-zero exit captures status code cleanly
        let bad_exit = run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffprobe"),
                args: os_args(["/nonexistent/input/path.mp4"]),
                working_dir: None,
                timeout: Duration::from_secs(5),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap_err();
        assert_eq!(
            bad_exit.code,
            djcs_domain::DomainErrorCode::MediaProcessingError
        );

        // Large stderr output (> 4096 bytes) is bounded cleanly without unbounded buffering
        let verbose_out = run_captured(
            ProcessRequest {
                program: discover_executable(None, "ffmpeg"),
                args: os_args(["-v", "debug", "-version"]),
                working_dir: None,
                timeout: Duration::from_secs(5),
            },
            CancellationToken::new(),
            None,
        )
        .await
        .unwrap();
        assert!(verbose_out.stderr_tail.len() <= MAX_STDERR_TAIL_BYTES);
    }
}
