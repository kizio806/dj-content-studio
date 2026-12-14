#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use crate::state::AppState;
use djcs_contracts::MediaKindDto;
use tauri::http::header::{
    ACCEPT_RANGES, ACCESS_CONTROL_ALLOW_ORIGIN, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE,
};
use tauri::http::{Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeResponder};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

pub fn parse_media_uri_path(path: &str) -> Option<(String, MediaKindDto)> {
    let trimmed = path.trim_start_matches('/');
    let mut parts = trimmed.split('/');
    let project_id = parts.next()?.trim();
    let kind_raw = parts.next()?.trim();
    if project_id.is_empty() || parts.next().is_some() {
        return None;
    }
    let kind = match kind_raw {
        "camera" => MediaKindDto::Camera,
        "master-audio" => MediaKindDto::MasterAudio,
        "render" => MediaKindDto::Render,
        "artwork-1" => MediaKindDto::Artwork1,
        "artwork-2" => MediaKindDto::Artwork2,
        _ => return None,
    };
    Some((project_id.to_string(), kind))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteRangeOutcome {
    Partial { start: u64, end: u64 },
    Unsatisfiable,
}

pub fn parse_byte_range_header(header_val: &str, total_len: u64) -> Option<ByteRangeOutcome> {
    if total_len == 0 {
        return Some(ByteRangeOutcome::Unsatisfiable);
    }
    let spec = header_val.trim().strip_prefix("bytes=")?;
    let (start_raw, end_raw) = spec.split_once('-')?;

    let start = if start_raw.is_empty() {
        let suffix_len = end_raw.parse::<u64>().ok()?;
        if suffix_len == 0 {
            return Some(ByteRangeOutcome::Unsatisfiable);
        }
        total_len.saturating_sub(suffix_len)
    } else {
        start_raw.parse::<u64>().ok()?
    };

    let end = if end_raw.is_empty() || start_raw.is_empty() {
        total_len - 1
    } else {
        end_raw.parse::<u64>().ok()?.min(total_len - 1)
    };

    if start > end || start >= total_len {
        return Some(ByteRangeOutcome::Unsatisfiable);
    }

    Some(ByteRangeOutcome::Partial { start, end })
}

pub fn handle_media_protocol(
    app_handle: AppHandle,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let uri_path = request.uri().path().to_string();
    let range_header = request
        .headers()
        .get(RANGE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    tauri::async_runtime::spawn(async move {
        let response = build_media_response(&app_handle, &uri_path, range_header.as_deref()).await;
        tracing::debug!(
            uri_path = %uri_path,
            range = ?range_header,
            status = %response.status(),
            "Served appmedia protocol request"
        );
        responder.respond(response);
    });
}

async fn build_media_response(
    app_handle: &AppHandle,
    uri_path: &str,
    range_header: Option<&str>,
) -> Response<Vec<u8>> {
    let Some((project_id, kind)) = parse_media_uri_path(uri_path) else {
        return error_response(StatusCode::NOT_FOUND, b"Invalid media asset path");
    };

    let state = app_handle.state::<AppState>();
    let Ok((file_path, mime)) = state.app.resolve_media_file_path(&project_id, kind).await else {
        return error_response(StatusCode::NOT_FOUND, b"Media asset not found");
    };

    let Ok(mut file) = tokio::fs::File::open(&file_path).await else {
        return error_response(StatusCode::NOT_FOUND, b"Media file missing on disk");
    };
    let Ok(meta) = file.metadata().await else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed inspecting file");
    };
    let total = meta.len();

    if let Some(raw_range) = range_header {
        match parse_byte_range_header(raw_range, total) {
            Some(ByteRangeOutcome::Partial { start, end }) => {
                // Cap individual chunk reads to 4 MiB so range streaming stays memory-bounded
                let clamped_end = end.min(start.saturating_add(4 * 1024 * 1024 - 1));
                let len = (clamped_end - start + 1) as usize;
                let mut buf = vec![0_u8; len];
                if file.seek(std::io::SeekFrom::Start(start)).await.is_err()
                    || file.read_exact(&mut buf).await.is_err()
                {
                    return error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        b"Failed reading byte range",
                    );
                }

                return Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(CONTENT_TYPE, mime)
                    .header(ACCEPT_RANGES, "bytes")
                    .header(
                        CONTENT_RANGE,
                        format!("bytes {start}-{clamped_end}/{total}"),
                    )
                    .header(CONTENT_LENGTH, buf.len().to_string())
                    .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                    .body(buf)
                    .unwrap_or_else(|_| {
                        error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Header build failure")
                    });
            }
            Some(ByteRangeOutcome::Unsatisfiable) | None => {
                return Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header(CONTENT_RANGE, format!("bytes */{total}"))
                    .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                    .body(Vec::new())
                    .unwrap_or_else(|_| {
                        error_response(StatusCode::RANGE_NOT_SATISFIABLE, b"Range error")
                    });
            }
        }
    }

    // Full response for non-range requests (artworks / short assets)
    if total > 32 * 1024 * 1024 {
        let len = 2 * 1024 * 1024_usize;
        let mut buf = vec![0_u8; len];
        if file.read_exact(&mut buf).await.is_err() {
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Read failure");
        }
        return Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header(CONTENT_TYPE, mime)
            .header(ACCEPT_RANGES, "bytes")
            .header(CONTENT_RANGE, format!("bytes 0-{}/{total}", len - 1))
            .header(CONTENT_LENGTH, len.to_string())
            .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(buf)
            .unwrap_or_else(|_| {
                error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Response err")
            });
    }

    let mut full = Vec::with_capacity(total as usize);
    if file.read_to_end(&mut full).await.is_err() {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed reading asset");
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, mime)
        .header(ACCEPT_RANGES, "bytes")
        .header(CONTENT_LENGTH, full.len().to_string())
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(full)
        .unwrap_or_else(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Response error"))
}

fn error_response(status: StatusCode, body: &[u8]) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "text/plain")
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body.to_vec())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_media_paths_safely() {
        assert_eq!(
            parse_media_uri_path("/123e4567-e89b-12d3-a456-426614174000/camera"),
            Some((
                "123e4567-e89b-12d3-a456-426614174000".to_string(),
                MediaKindDto::Camera
            ))
        );
        assert_eq!(
            parse_media_uri_path("123e4567-e89b-12d3-a456-426614174000/master-audio"),
            Some((
                "123e4567-e89b-12d3-a456-426614174000".to_string(),
                MediaKindDto::MasterAudio
            ))
        );
        assert_eq!(
            parse_media_uri_path("/123e4567-e89b-12d3-a456-426614174000/render"),
            Some((
                "123e4567-e89b-12d3-a456-426614174000".to_string(),
                MediaKindDto::Render
            ))
        );
        assert!(parse_media_uri_path("/id/unknown").is_none());
        assert!(parse_media_uri_path("/id/camera/extra").is_none());
        assert!(parse_media_uri_path("/").is_none());
        assert!(parse_media_uri_path("/ /camera").is_none());
    }

    #[test]
    fn parses_http_byte_ranges() {
        assert_eq!(
            parse_byte_range_header("bytes=0-99", 1000),
            Some(ByteRangeOutcome::Partial { start: 0, end: 99 })
        );
        assert_eq!(
            parse_byte_range_header("bytes=500-", 1000),
            Some(ByteRangeOutcome::Partial {
                start: 500,
                end: 999
            })
        );
        assert_eq!(
            parse_byte_range_header("bytes=-100", 1000),
            Some(ByteRangeOutcome::Partial {
                start: 900,
                end: 999
            })
        );
        assert_eq!(
            parse_byte_range_header("bytes=-0", 1000),
            Some(ByteRangeOutcome::Unsatisfiable)
        );
        assert_eq!(
            parse_byte_range_header("bytes=500-200", 1000),
            Some(ByteRangeOutcome::Unsatisfiable)
        );
        assert_eq!(
            parse_byte_range_header("bytes=0-1", 0),
            Some(ByteRangeOutcome::Unsatisfiable)
        );
        assert_eq!(
            parse_byte_range_header("bytes=1500-2000", 1000),
            Some(ByteRangeOutcome::Unsatisfiable)
        );
        assert_eq!(parse_byte_range_header("items=0-10", 1000), None);
    }
}
