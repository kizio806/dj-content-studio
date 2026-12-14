#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use async_trait::async_trait;
use base64::Engine as _;
use djcs_assets::{validate_safe_svg, ImageProcessor, ProcessedArtwork, MAX_INPUT_IMAGE_DIMENSION};
use djcs_domain::{DomainError, DomainResult};
use djcs_storage::replace_file_safely_sync;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::path::Path;
use std::sync::Arc;

const LIBERATION_SANS_REGULAR: &[u8] = include_bytes!("../fonts/LiberationSans-Regular.ttf");
const LIBERATION_SANS_BOLD: &[u8] = include_bytes!("../fonts/LiberationSans-Bold.ttf");

#[derive(Debug, Clone)]
pub struct RustImageProcessor {
    font_resolver: Arc<usvg::FontdbResolver>,
}

impl RustImageProcessor {
    #[must_use]
    pub fn new() -> Self {
        let resolver = usvg::FontdbResolver::new(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_system_fonts();
            db.load_font_data(LIBERATION_SANS_REGULAR.to_vec());
            db.load_font_data(LIBERATION_SANS_BOLD.to_vec());
            db.set_sans_serif_family("Liberation Sans");
            db.set_serif_family("Liberation Sans");
            db
        });
        Self {
            font_resolver: Arc::new(resolver),
        }
    }
}

impl Default for RustImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ImageProcessor for RustImageProcessor {
    async fn process_track_artwork(
        &self,
        source_path: &Path,
        dest_png_path: &Path,
        target_size_px: u32,
    ) -> DomainResult<ProcessedArtwork> {
        let src = source_path.to_path_buf();
        let dest = dest_png_path.to_path_buf();

        tokio::task::spawn_blocking(move || process_artwork_sync(&src, &dest, target_size_px))
            .await
            .map_err(|err| DomainError::internal(format!("Artwork worker task failed: {err}")))?
    }

    async fn read_artwork_as_data_uri(&self, png_path: &Path) -> DomainResult<String> {
        let bytes = tokio::fs::read(png_path).await.map_err(|err| {
            DomainError::not_found(format!(
                "Artwork file '{}' not found: {err}",
                png_path.display()
            ))
        })?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(format!("data:image/png;base64,{encoded}"))
    }

    async fn rasterize_svg_overlay(&self, svg: &str, dest_png_path: &Path) -> DomainResult<()> {
        validate_safe_svg(svg)?;
        let svg_owned = svg.to_string();
        let dest = dest_png_path.to_path_buf();
        let font_resolver = Arc::clone(&self.font_resolver);

        tokio::task::spawn_blocking(move || rasterize_svg_sync(&svg_owned, &dest, &font_resolver))
            .await
            .map_err(|err| DomainError::internal(format!("SVG rasterizer task failed: {err}")))?
    }
}

fn write_atomic_png_with<F>(dest_png_path: &Path, prefix: &str, write_fn: F) -> DomainResult<u64>
where
    F: FnOnce(&Path) -> DomainResult<()>,
{
    let parent = dest_png_path
        .parent()
        .ok_or_else(|| DomainError::internal("Invalid PNG destination path"))?;
    std::fs::create_dir_all(parent)
        .map_err(|err| DomainError::internal(format!("Failed creating output dir: {err}")))?;

    let tmp_path = parent.join(format!(".{prefix}.{}.tmp.png", uuid::Uuid::new_v4()));
    if let Err(err) = write_fn(&tmp_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }

    let byte_length = std::fs::metadata(&tmp_path)
        .map_err(|err| DomainError::internal(format!("Failed inspecting temporary PNG: {err}")))?
        .len();

    replace_file_safely_sync(&tmp_path, dest_png_path)?;
    Ok(byte_length)
}

fn process_artwork_sync(
    source_path: &Path,
    dest_png_path: &Path,
    target_size_px: u32,
) -> DomainResult<ProcessedArtwork> {
    if target_size_px == 0 || target_size_px > MAX_INPUT_IMAGE_DIMENSION {
        return Err(DomainError::validation("Invalid target artwork dimension"));
    }

    let reader = ImageReader::open(source_path)
        .map_err(|err| DomainError::not_found(format!("Failed to open artwork: {err}")))?
        .with_guessed_format()
        .map_err(|err| {
            DomainError::unsupported_media(format!("Failed to detect artwork image format: {err}"))
        })?;

    let format = reader
        .format()
        .ok_or_else(|| DomainError::unsupported_media("Artwork file is not a recognized image"))?;

    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) {
        return Err(DomainError::unsupported_media(
            "Artwork must be a PNG, JPEG, or WebP image",
        ));
    }

    let mut decoder = reader.into_decoder().map_err(|err| {
        DomainError::unsupported_media(format!("Artwork file is corrupted or unsupported: {err}"))
    })?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || w > MAX_INPUT_IMAGE_DIMENSION || h > MAX_INPUT_IMAGE_DIMENSION {
        return Err(DomainError::unsupported_media(format!(
            "Artwork dimensions {w}x{h} exceed allowed bounds (1..={MAX_INPUT_IMAGE_DIMENSION})"
        )));
    }

    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|err| {
        DomainError::unsupported_media(format!("Failed to decode artwork pixels: {err}"))
    })?;
    img.apply_orientation(orientation);

    let resized = img.resize_to_fill(target_size_px, target_size_px, FilterType::Lanczos3);
    let byte_length = write_atomic_png_with(dest_png_path, "art", |tmp_path| {
        resized
            .save_with_format(tmp_path, ImageFormat::Png)
            .map_err(|err| {
                DomainError::media_processing(format!("Failed encoding artwork PNG: {err}"))
            })
    })?;

    Ok(ProcessedArtwork {
        width: target_size_px,
        height: target_size_px,
        byte_length,
    })
}

fn rasterize_svg_sync(
    svg: &str,
    dest_png_path: &Path,
    font_resolver: &usvg::FontdbResolver,
) -> DomainResult<()> {
    let opt = usvg::Options {
        font_family: "Liberation Sans".to_string(),
        ..usvg::Options::default()
    };
    let resolvers = usvg::Resolvers {
        font: font_resolver,
        ..usvg::Resolvers::default()
    };

    let tree = usvg::Tree::from_str(svg, &opt, &resolvers).map_err(|err| {
        DomainError::media_processing(format!("Failed to parse SVG overlay: {err}"))
    })?;

    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| DomainError::media_processing("Failed to allocate overlay pixel buffer"))?;

    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );

    let _ = write_atomic_png_with(dest_png_path, "overlay", |tmp_path| {
        pixmap.save_png(tmp_path).map_err(|err| {
            DomainError::media_processing(format!("Failed writing overlay PNG: {err}"))
        })
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_domain::TrackSlot;
    use djcs_templates::{
        build_transition_overlay_svg, OverlayTrackInfo, ThemeConfig, ThemePalette, ThemeTypography,
        TransitionOverlayInput,
    };
    use image::{ImageBuffer, Rgba};
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[tokio::test]
    async fn normalizes_artwork_and_rasterizes_svg_with_visible_text_and_embedded_art() {
        let tmp = TempDir::new().unwrap();
        let src_jpg = tmp.path().join("cover.jpg");
        let dest_art = tmp.path().join("assets/track-1.png");
        let overlay_png = tmp.path().join("overlay.png");

        // Create a real 300x150 JPEG cover
        let img = ImageBuffer::from_pixel(300, 150, Rgba([200_u8, 50, 50, 255]));
        DynamicImage::ImageRgba8(img)
            .to_rgb8()
            .save_with_format(&src_jpg, ImageFormat::Jpeg)
            .unwrap();

        let processor = RustImageProcessor::new();
        let meta = processor
            .process_track_artwork(&src_jpg, &dest_art, 440)
            .await
            .unwrap();
        assert_eq!(meta.width, 440);
        assert_eq!(meta.height, 440);
        assert!(meta.byte_length > 100);

        let data_uri = processor.read_artwork_as_data_uri(&dest_art).await.unwrap();
        assert!(data_uri.starts_with("data:image/png;base64,"));

        let theme = ThemeConfig {
            id: "default".to_string(),
            name: "Default".to_string(),
            brand_label: "STUDIO TEST".to_string(),
            palette: ThemePalette {
                background: "#0E0F12".to_string(),
                surface: "#181A20".to_string(),
                text_primary: "#F4F4F6".to_string(),
                text_secondary: "#A1A7B3".to_string(),
                accent: "#C83232".to_string(),
                border: "#2A2E38".to_string(),
            },
            typography: ThemeTypography {
                font_family: "Liberation Sans, sans-serif".to_string(),
                title_weight: 700,
                label_weight: 600,
            },
        };
        let mut uris = HashMap::new();
        uris.insert(TrackSlot::Slot1, data_uri);
        let tracks = vec![
            OverlayTrackInfo {
                slot: TrackSlot::Slot1,
                title: "Opening Acid".to_string(),
                artist: Some("Artist One".to_string()),
            },
            OverlayTrackInfo {
                slot: TrackSlot::Slot2,
                title: "Peak Drop".to_string(),
                artist: None,
            },
        ];

        let svg = build_transition_overlay_svg(&TransitionOverlayInput {
            theme: &theme,
            brand_label: None,
            tracks: &tracks,
            artwork_data_uris: &uris,
        })
        .unwrap();

        processor
            .rasterize_svg_overlay(&svg, &overlay_png)
            .await
            .unwrap();

        let decoded = image::open(&overlay_png).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (1080, 1920));
        assert_eq!(decoded.get_pixel(540, 960).0[3], 0);
        // Bottom/mid area below top overlay scrim remains 100% transparent so full-frame video shows through
        assert_eq!(decoded.get_pixel(540, 500).0[3], 0);

        let mut bright_title_pixels = 0_u32;
        for y in 300..345 {
            for x in 70..280 {
                let p = decoded.get_pixel(x, y).0;
                if p[0] > 200 && p[1] > 200 && p[2] > 200 {
                    bright_title_pixels += 1;
                }
            }
        }
        assert!(
            bright_title_pixels > 50,
            "Expected rendered title text glyphs below Slot 1 cover, got {bright_title_pixels} bright pixels"
        );
        // Artist line must NOT be rendered beneath the title pill
        assert!(!svg.contains("Artist One"));
    }

    #[tokio::test]
    async fn rejects_invalid_artwork_and_unsafe_svg() {
        let tmp = TempDir::new().unwrap();
        let bad = tmp.path().join("bad.jpg");
        tokio::fs::write(&bad, b"not an image").await.unwrap();

        let processor = RustImageProcessor::new();
        assert!(processor
            .process_track_artwork(&bad, &tmp.path().join("out.png"), 440)
            .await
            .is_err());

        assert!(processor
            .rasterize_svg_overlay(
                r#"<svg><script>bad()</script></svg>"#,
                &tmp.path().join("bad.png")
            )
            .await
            .is_err());

        // WebP non-square crop + transparent RGBA PNG alpha preservation
        let webp_src = tmp.path().join("cover.webp");
        let webp_dest = tmp.path().join("assets/webp-out.png");
        let webp_buf = ImageBuffer::from_pixel(160, 320, Rgba([40_u8, 180, 90, 255]));
        DynamicImage::ImageRgba8(webp_buf)
            .save_with_format(&webp_src, ImageFormat::WebP)
            .unwrap();
        let webp_meta = processor
            .process_track_artwork(&webp_src, &webp_dest, 440)
            .await
            .unwrap();
        assert_eq!((webp_meta.width, webp_meta.height), (440, 440));
        assert_eq!(
            image::open(&webp_dest).unwrap().to_rgba8().dimensions(),
            (440, 440)
        );

        let alpha_src = tmp.path().join("alpha.png");
        let alpha_dest = tmp.path().join("assets/alpha-out.png");
        let mut alpha_buf = ImageBuffer::from_pixel(200, 200, Rgba([0_u8, 0, 0, 0]));
        alpha_buf.put_pixel(100, 100, Rgba([255, 255, 255, 255]));
        DynamicImage::ImageRgba8(alpha_buf)
            .save_with_format(&alpha_src, ImageFormat::Png)
            .unwrap();
        processor
            .process_track_artwork(&alpha_src, &alpha_dest, 440)
            .await
            .unwrap();
        let normalized_alpha = image::open(&alpha_dest).unwrap().to_rgba8();
        assert_eq!(normalized_alpha.dimensions(), (440, 440));
        assert_eq!(normalized_alpha.get_pixel(0, 0).0[3], 0);
    }
}
