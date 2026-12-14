#![allow(clippy::unwrap_used, clippy::expect_used)]

use criterion::{criterion_group, criterion_main, Criterion};
use djcs_domain::TrackSlot;
use djcs_templates::{
    build_transition_overlay_svg, OverlayTrackInfo, ThemeConfig, ThemePalette, ThemeTypography,
    TransitionOverlayInput,
};
use std::collections::HashMap;
use std::hint::black_box;

fn bench_svg_overlay(c: &mut Criterion) {
    let theme = ThemeConfig {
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
            font_family: "Inter".to_string(),
            title_weight: 700,
            label_weight: 500,
        },
    };
    let tracks = [
        OverlayTrackInfo {
            slot: TrackSlot::Slot1,
            title: "Midnight Pulse & Bass <Live Edit>".to_string(),
            artist: Some("Artist One".to_string()),
        },
        OverlayTrackInfo {
            slot: TrackSlot::Slot2,
            title: "Warehouse Acid (Extended Mix)".to_string(),
            artist: Some("Artist Two".to_string()),
        },
    ];
    let arts = HashMap::new();

    c.bench_function("build_transition_overlay_svg", |b| {
        b.iter(|| {
            let svg = build_transition_overlay_svg(black_box(&TransitionOverlayInput {
                theme: &theme,
                brand_label: Some("DJ STUDIO LIVE"),
                tracks: &tracks,
                artwork_data_uris: &arts,
            }))
            .unwrap();
            assert!(!svg.is_empty());
        });
    });
}

criterion_group!(benches, bench_svg_overlay);
criterion_main!(benches);
