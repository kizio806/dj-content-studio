#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod models;
mod svg;

pub use models::{
    OverlayTrackInfo, TemplateId, ThemeConfig, ThemePalette, ThemeRepository, ThemeTypography,
    TransitionOverlayInput, TransitionTemplateSpec, VideoRegion, TRANSITION_TEMPLATE_SPEC,
};
pub use svg::{build_transition_overlay_svg, escape_xml, truncate_chars, validate_png_data_uri};

#[cfg(test)]
mod tests {
    use super::*;
    use djcs_domain::TrackSlot;
    use std::collections::HashMap;

    fn sample_theme() -> ThemeConfig {
        ThemeConfig {
            id: "default".to_string(),
            name: "Studio Default".to_string(),
            brand_label: "DJ STUDIO".to_string(),
            palette: ThemePalette {
                background: "#0E0F12".to_string(),
                surface: "#181A20".to_string(),
                text_primary: "#F4F4F6".to_string(),
                text_secondary: "#A1A7B3".to_string(),
                accent: "#E5E7EB".to_string(),
                border: "#2A2E38".to_string(),
            },
            typography: ThemeTypography {
                font_family: "Inter, sans-serif".to_string(),
                title_weight: 700,
                label_weight: 500,
            },
        }
    }

    #[test]
    fn escapes_xml_and_truncates_unicode_safely() {
        let theme = sample_theme();
        let tracks = vec![
            OverlayTrackInfo {
                slot: TrackSlot::Slot1,
                title: "A & B <Live> \"Mix\" '26 Łukasz 🎧 Very Long Track Title Exceeding Limit"
                    .to_string(),
                artist: Some("DJ Test & Co.".to_string()),
            },
            OverlayTrackInfo {
                slot: TrackSlot::Slot2,
                title: "Second Track".to_string(),
                artist: None,
            },
        ];
        let uris = HashMap::new();
        let svg = build_transition_overlay_svg(&TransitionOverlayInput {
            theme: &theme,
            brand_label: Some("BRAND <X> & CO"),
            tracks: &tracks,
            artwork_data_uris: &uris,
        })
        .unwrap();

        assert!(!svg.contains("BRAND"));
        assert!(!svg.contains("DJ Test"));
        assert!(svg.contains("A &amp; B &lt;Live&gt; &quot;Mix&quot;"));
        assert!(!svg.contains("<Live>"));
        assert!(svg.contains("01"));
        assert!(svg.contains("02"));
    }

    #[test]
    fn rejects_external_href_in_artwork_uri() {
        let theme = sample_theme();
        let mut uris = HashMap::new();
        uris.insert(
            TrackSlot::Slot1,
            "https://evil.example/ssrf.png".to_string(),
        );
        let err = build_transition_overlay_svg(&TransitionOverlayInput {
            theme: &theme,
            brand_label: None,
            tracks: &[],
            artwork_data_uris: &uris,
        })
        .unwrap_err();
        assert_eq!(err.code, djcs_domain::DomainErrorCode::ValidationError);
    }

    #[test]
    fn validates_theme_colors_and_weights() {
        let mut bad = sample_theme();
        bad.palette.accent = "red".to_string();
        assert!(bad.validate().is_err());

        let mut bad_weight = sample_theme();
        bad_weight.typography.title_weight = 50;
        assert!(bad_weight.validate().is_err());
    }
}
