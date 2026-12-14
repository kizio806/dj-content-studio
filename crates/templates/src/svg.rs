use crate::models::{
    OverlayTrackInfo, ThemePalette, TransitionOverlayInput, TRANSITION_TEMPLATE_SPEC,
};
use djcs_domain::{DomainError, DomainResult, TrackSlot};

#[must_use]
pub fn escape_xml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[must_use]
pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    let trimmed = value.trim();
    if max_chars == 0 {
        return String::new();
    }
    let count = trimmed.chars().count();
    if count <= max_chars {
        return trimmed.to_string();
    }
    let prefix: String = trimmed.chars().take(max_chars - 1).collect();
    format!("{prefix}…")
}

/// Validates data URI for embedded PNG artwork so untrusted external URIs are never injected into SVG.
pub fn validate_png_data_uri(uri: &str) -> DomainResult<&str> {
    if uri.starts_with("data:image/png;base64,")
        && uri
            .bytes()
            .all(|b| !matches!(b, b'"' | b'\'' | b'<' | b'>' | b'&'))
    {
        Ok(uri)
    } else {
        Err(DomainError::validation(
            "Embedded artwork URI must be a safe PNG base64 data URI",
        ))
    }
}

struct TrackPanelInput<'a> {
    x: u32,
    artwork_y: u32,
    artwork_size: u32,
    slot: TrackSlot,
    track: Option<&'a OverlayTrackInfo>,
    palette: &'a ThemePalette,
    art_uri: Option<&'a str>,
}

/// Builds the 1080x1920 transparent full-frame video overlay SVG:
/// top dual track covers with title-only labels centered underneath (no artist, no brand banner).
pub fn build_transition_overlay_svg(input: &TransitionOverlayInput<'_>) -> DomainResult<String> {
    input.theme.validate()?;

    let spec = TRANSITION_TEMPLATE_SPEC;
    let palette = &input.theme.palette;

    let track1 = input.tracks.iter().find(|t| t.slot == TrackSlot::Slot1);
    let track2 = input.tracks.iter().find(|t| t.slot == TrackSlot::Slot2);

    let left_card_x = 64_u32;
    let right_card_x = spec.width - 64 - spec.artwork_size;
    let artwork_y = 64_u32;

    let left_panel = render_track_panel(&TrackPanelInput {
        x: left_card_x,
        artwork_y,
        artwork_size: spec.artwork_size,
        slot: TrackSlot::Slot1,
        track: track1,
        palette,
        art_uri: input
            .artwork_data_uris
            .get(&TrackSlot::Slot1)
            .map(String::as_str),
    })?;
    let right_panel = render_track_panel(&TrackPanelInput {
        x: right_card_x,
        artwork_y,
        artwork_size: spec.artwork_size,
        slot: TrackSlot::Slot2,
        track: track2,
        palette,
        art_uri: input
            .artwork_data_uris
            .get(&TrackSlot::Slot2)
            .map(String::as_str),
    })?;

    let center_x = spec.width / 2;
    let marker_y = artwork_y + spec.artwork_size / 2;

    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">
  <defs>
    <linearGradient id="top-overlay-scrim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{bg}" stop-opacity="0.72" />
      <stop offset="72%" stop-color="{bg}" stop-opacity="0.34" />
      <stop offset="100%" stop-color="{bg}" stop-opacity="0" />
    </linearGradient>
  </defs>
  <rect x="0" y="0" width="{width}" height="420" fill="url(#top-overlay-scrim)" />

  {left_panel}
  {right_panel}

  <circle cx="{center_x}" cy="{marker_y}" r="32" fill="{surface}" fill-opacity="0.78" stroke="{accent}" stroke-width="3" />
  <path d="M {arrow_l} {marker_y} L {arrow_r} {marker_y} M {arrow_h1} {arrow_t} L {arrow_h2} {marker_y} L {arrow_h1} {arrow_b}" stroke="{text_primary}" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" fill="none" />
</svg>"#,
        width = spec.width,
        height = spec.height,
        bg = palette.background,
        accent = palette.accent,
        text_primary = palette.text_primary,
        surface = palette.surface,
        arrow_l = center_x - 11,
        arrow_r = center_x + 9,
        arrow_h1 = center_x + 1,
        arrow_h2 = center_x + 11,
        arrow_t = marker_y - 8,
        arrow_b = marker_y + 8,
    ))
}

fn render_track_panel(panel: &TrackPanelInput<'_>) -> DomainResult<String> {
    let slot_num = panel.slot.as_u8();
    let x = panel.x;
    let artwork_y = panel.artwork_y;
    let artwork_size = panel.artwork_size;
    let palette = panel.palette;

    let default_title = format!("Track {slot_num}");
    let title = escape_xml(&truncate_chars(
        panel
            .track
            .map(|t| t.title.as_str())
            .unwrap_or(&default_title),
        22,
    ));

    let center_x = x + artwork_size / 2;
    let pill_w = 312_u32;
    let pill_x = center_x.saturating_sub(pill_w / 2);
    let pill_y = artwork_y + artwork_size + 14;
    let title_y = pill_y + 32;

    let art_element = if let Some(uri) = panel.art_uri {
        let safe_uri = validate_png_data_uri(uri)?;
        format!(
            r#"<image href="{safe_uri}" x="{x}" y="{artwork_y}" width="{artwork_size}" height="{artwork_size}" preserveAspectRatio="xMidYMid slice" clip-path="url(#art-clip-{slot_num})" />"#
        )
    } else {
        format!(
            r#"<rect x="{x}" y="{artwork_y}" width="{artwork_size}" height="{artwork_size}" rx="14" fill="{surface}" fill-opacity="0.82" stroke="{border}" stroke-width="2" />
       <text x="{center_x}" y="{cy}" text-anchor="middle" fill="{text_secondary}" font-family="sans-serif" font-size="28" font-weight="600">0{slot_num}</text>"#,
            surface = palette.surface,
            border = palette.border,
            cy = artwork_y + artwork_size / 2 + 10,
            text_secondary = palette.text_secondary,
        )
    };

    Ok(format!(
        r#"
    <defs>
      <clipPath id="art-clip-{slot_num}">
        <rect x="{x}" y="{artwork_y}" width="{artwork_size}" height="{artwork_size}" rx="14" />
      </clipPath>
    </defs>
    {art_element}
    <rect x="{x}" y="{artwork_y}" width="{artwork_size}" height="{artwork_size}" rx="14" fill="none" stroke="{border}" stroke-width="2" />
    <rect x="{pill_x}" y="{pill_y}" width="{pill_w}" height="46" rx="10" fill="{bg}" fill-opacity="0.72" />
    <text x="{center_x}" y="{title_y}" text-anchor="middle" fill="{text_primary}" font-family="sans-serif" font-size="25" font-weight="700">{title}</text>
"#,
        bg = palette.background,
        border = palette.border,
        text_primary = palette.text_primary,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ThemeConfig, ThemePalette, ThemeTypography};
    use proptest::prelude::*;
    use quick_xml::events::Event;
    use quick_xml::Reader;
    use std::collections::HashMap;

    fn sample_theme() -> ThemeConfig {
        ThemeConfig {
            id: "default".to_string(),
            name: "Default".to_string(),
            brand_label: "STUDIO".to_string(),
            palette: ThemePalette {
                background: "#0E0F12".to_string(),
                surface: "#181A20".to_string(),
                text_primary: "#F4F4F6".to_string(),
                text_secondary: "#A1A7B3".to_string(),
                accent: "#E5E7EB".to_string(),
                border: "#2A2E38".to_string(),
            },
            typography: ThemeTypography {
                font_family: "Inter".to_string(),
                title_weight: 700,
                label_weight: 500,
            },
        }
    }

    proptest! {
        #[test]
        fn generated_svg_remains_well_formed_xml_for_arbitrary_user_strings(
            brand in "\\PC{0,50}",
            title1 in "\\PC{1,60}",
            artist1 in "\\PC{0,60}",
            title2 in "\\PC{1,60}",
        ) {
            let theme = sample_theme();
            let tracks = [
                OverlayTrackInfo {
                    slot: TrackSlot::Slot1,
                    title: title1,
                    artist: Some(artist1),
                },
                OverlayTrackInfo {
                    slot: TrackSlot::Slot2,
                    title: title2,
                    artist: None,
                },
            ];
            let arts = HashMap::new();
            let svg = build_transition_overlay_svg(&TransitionOverlayInput {
                theme: &theme,
                brand_label: Some(&brand),
                tracks: &tracks,
                artwork_data_uris: &arts,
            })
            .unwrap();

            prop_assert!(!svg.contains("TRANSITION"));
            prop_assert!(!svg.contains("STUDIO"));

            let mut reader = Reader::from_str(&svg);
            let mut buf = Vec::new();
            loop {
                match reader.read_event_into(&mut buf) {
                    Ok(Event::Eof) => break,
                    Ok(_) => buf.clear(),
                    Err(err) => prop_assert!(false, "Invalid XML emitted: {err}"),
                }
            }
        }
    }

    #[test]
    fn rejects_malicious_png_data_uris() {
        assert!(validate_png_data_uri("https://evil.example/a.png").is_err());
        assert!(validate_png_data_uri("data:image/png;base64,abc\"onload=\"alert(1)").is_err());
        assert!(validate_png_data_uri("data:image/png;base64,AQID").is_ok());
    }
}
