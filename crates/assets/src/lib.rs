#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_MAX_ARTWORK_SIZE_BYTES: u64 = 20_971_520;
pub const DEFAULT_ARTWORK_SIZE_PX: u32 = 440;
pub const MAX_INPUT_IMAGE_DIMENSION: u32 = 8192;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessedArtwork {
    pub width: u32,
    pub height: u32,
    pub byte_length: u64,
}

#[async_trait]
pub trait ImageProcessor: Send + Sync {
    async fn process_track_artwork(
        &self,
        source_path: &Path,
        dest_png_path: &Path,
        target_size_px: u32,
    ) -> DomainResult<ProcessedArtwork>;

    async fn read_artwork_as_data_uri(&self, png_path: &Path) -> DomainResult<String>;

    async fn rasterize_svg_overlay(&self, svg: &str, dest_png_path: &Path) -> DomainResult<()>;
}

pub fn validate_artwork_bytes_len(len: u64, max_bytes: u64) -> DomainResult<()> {
    if len == 0 {
        return Err(DomainError::unsupported_media(
            "Artwork image file is empty",
        ));
    }
    if len > max_bytes {
        return Err(DomainError::payload_too_large(format!(
            "Artwork image exceeds maximum size of {max_bytes} bytes"
        )));
    }
    Ok(())
}

const MAX_SVG_BYTES: usize = 16 * 1024 * 1024;

fn is_allowed_svg_element(name: &str) -> bool {
    matches!(
        name,
        "svg"
            | "g"
            | "defs"
            | "rect"
            | "circle"
            | "ellipse"
            | "line"
            | "polyline"
            | "polygon"
            | "path"
            | "text"
            | "tspan"
            | "image"
            | "clipPath"
            | "linearGradient"
            | "radialGradient"
            | "stop"
            | "title"
            | "desc"
    )
}

/// Validates that an SVG document uses only allowlisted SVG elements and safe attributes
/// (no scripts, foreignObject, event handlers, entity-encoded script URLs, or external URLs).
pub fn validate_safe_svg(svg: &str) -> DomainResult<()> {
    if svg.len() > MAX_SVG_BYTES {
        return Err(DomainError::payload_too_large("SVG exceeds 16 MB limit"));
    }

    let mut reader = Reader::from_str(svg);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut seen_svg = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let name = e.name();
                let local = name.local_name();
                if !is_allowed_svg_element(local.as_ref()) {
                    return Err(DomainError::validation(format!(
                        "SVG contains disallowed element: {}",
                        local.as_ref()
                    )));
                }
                if local.as_ref() == "svg" {
                    seen_svg = true;
                }

                for attr_res in e.attributes() {
                    let attr = attr_res.map_err(|err| {
                        DomainError::validation(format!("Malformed SVG attribute: {err}"))
                    })?;
                    let key_lower = attr.key.as_ref().trim().to_ascii_lowercase();
                    if key_lower.starts_with("on") {
                        return Err(DomainError::validation(
                            "SVG contains forbidden event-handler attribute",
                        ));
                    }

                    let val = attr
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|err| {
                            DomainError::validation(format!("Malformed SVG attribute value: {err}"))
                        })?;
                    let val_lower = val.trim().to_ascii_lowercase();

                    if key_lower == "xmlns" || key_lower == "xmlns:xlink" {
                        if val_lower != "http://www.w3.org/2000/svg"
                            && val_lower != "http://www.w3.org/1999/xlink"
                        {
                            return Err(DomainError::validation(
                                "SVG contains disallowed XML namespace",
                            ));
                        }
                        continue;
                    }

                    if val_lower.contains("javascript:")
                        || val_lower.contains("vbscript:")
                        || val_lower.contains("data:text/")
                    {
                        return Err(DomainError::validation(
                            "SVG contains forbidden script or event-handler content",
                        ));
                    }
                    if val_lower.contains("http://")
                        || val_lower.contains("https://")
                        || val_lower.contains("file://")
                        || val_lower.contains("ftp://")
                        || val_lower.starts_with("//")
                    {
                        return Err(DomainError::validation(
                            "SVG must not reference external URLs",
                        ));
                    }
                }
            }
            Ok(Event::DocType(_)) | Ok(Event::PI(_)) => {
                return Err(DomainError::validation(
                    "SVG must not contain DOCTYPE or processing instructions",
                ));
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(DomainError::validation(format!(
                    "Invalid SVG XML syntax: {err}"
                )));
            }
            _ => {}
        }
        buf.clear();
    }

    if !seen_svg {
        return Err(DomainError::validation("SVG must contain an <svg> element"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_artwork_size_bounds() {
        assert!(validate_artwork_bytes_len(0, DEFAULT_MAX_ARTWORK_SIZE_BYTES).is_err());
        assert!(validate_artwork_bytes_len(
            DEFAULT_MAX_ARTWORK_SIZE_BYTES + 1,
            DEFAULT_MAX_ARTWORK_SIZE_BYTES
        )
        .is_err());
        assert!(validate_artwork_bytes_len(1024, DEFAULT_MAX_ARTWORK_SIZE_BYTES).is_ok());
    }

    #[test]
    fn rejects_unsafe_svg_constructs() {
        assert!(validate_safe_svg(
            r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="10" height="10"/></svg>"#
        )
        .is_ok());
        assert!(validate_safe_svg(r#"<svg><script>alert(1)</script></svg>"#).is_err());
        assert!(validate_safe_svg(
            r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="http://evil.example/a.png"/></svg>"#
        )
        .is_err());
        assert!(
            validate_safe_svg(r#"<svg><image href="https://evil.example/a.png"/></svg>"#).is_err()
        );
        assert!(validate_safe_svg(r#"<svg><image href="file:///etc/passwd"/></svg>"#).is_err());
        assert!(validate_safe_svg(r#"<svg onload="alert(1)"></svg>"#).is_err());
        assert!(validate_safe_svg(r#"<svg><image href="vbscript:msgbox(1)"/></svg>"#).is_err());
        assert!(validate_safe_svg(
            r#"<svg><image href="data:text/html,<script>1</script>"/></svg>"#
        )
        .is_err());
        // Bypass vectors caught by structural XML parser
        assert!(
            validate_safe_svg(r#"<svg><foreignObject><div>hi</div></foreignObject></svg>"#)
                .is_err()
        );
        assert!(validate_safe_svg(r#"<svg onload = "alert(1)"></svg>"#).is_err());
        assert!(validate_safe_svg(r#"<svg onfocus="alert(1)"></svg>"#).is_err());
        assert!(
            validate_safe_svg(r#"<svg><image href="&#x6a;avascript:alert(1)"/></svg>"#).is_err()
        );
        assert!(validate_safe_svg(r#"<svg><image href="//evil.example/a.png"/></svg>"#).is_err());
        assert!(
            validate_safe_svg(r#"<svg><image href="ftp://evil.example/a.png"/></svg>"#).is_err()
        );
    }
}
