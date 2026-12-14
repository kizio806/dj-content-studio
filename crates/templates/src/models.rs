use async_trait::async_trait;
use djcs_domain::{DomainError, DomainResult, ThemeId, TrackSlot};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TemplateId {
    #[default]
    Transition,
}

impl TemplateId {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Transition => "transition",
        }
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim() {
            "transition" => Ok(Self::Transition),
            _ => Err(DomainError::validation(format!(
                "Unsupported template ID: {raw}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    pub background: String,
    pub surface: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent: String,
    pub border: String,
}

impl ThemePalette {
    pub fn validate(&self) -> DomainResult<()> {
        for (name, hex) in [
            ("background", &self.background),
            ("surface", &self.surface),
            ("textPrimary", &self.text_primary),
            ("textSecondary", &self.text_secondary),
            ("accent", &self.accent),
            ("border", &self.border),
        ] {
            if !is_valid_hex_color(hex) {
                return Err(DomainError::validation(format!(
                    "Theme palette color '{name}' must be #RRGGBB hex"
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTypography {
    pub font_family: String,
    pub title_weight: u16,
    pub label_weight: u16,
}

impl ThemeTypography {
    pub fn validate(&self) -> DomainResult<()> {
        if self.font_family.trim().is_empty() {
            return Err(DomainError::validation(
                "Theme typography fontFamily must not be empty",
            ));
        }
        if !(100..=900).contains(&self.title_weight) || !(100..=900).contains(&self.label_weight) {
            return Err(DomainError::validation(
                "Theme typography font weights must be between 100 and 900",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeConfig {
    pub id: String,
    pub name: String,
    pub brand_label: String,
    pub palette: ThemePalette,
    pub typography: ThemeTypography,
}

impl ThemeConfig {
    pub fn validate(&self) -> DomainResult<()> {
        ThemeId::parse(&self.id)?;
        let name_len = self.name.trim().chars().count();
        let brand_len = self.brand_label.trim().chars().count();
        if !(1..=80).contains(&name_len) {
            return Err(DomainError::validation(
                "Theme name must be 1..=80 characters",
            ));
        }
        if !(1..=40).contains(&brand_len) {
            return Err(DomainError::validation(
                "Theme brandLabel must be 1..=40 characters",
            ));
        }
        self.palette.validate()?;
        self.typography.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionTemplateSpec {
    pub id: TemplateId,
    pub name: &'static str,
    pub description: &'static str,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub header_height: u32,
    pub video_region: VideoRegion,
    pub artwork_size: u32,
}

pub const TRANSITION_TEMPLATE_SPEC: TransitionTemplateSpec = TransitionTemplateSpec {
    id: TemplateId::Transition,
    name: "Video Overlay",
    description:
        "Full-frame 9:16 vertical camera video with transparent top dual-cover track title overlays.",
    width: 1080,
    height: 1920,
    fps: 30,
    header_height: 0,
    video_region: VideoRegion {
        x: 0,
        y: 0,
        width: 1080,
        height: 1920,
    },
    artwork_size: 220,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayTrackInfo {
    pub slot: TrackSlot,
    pub title: String,
    pub artist: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TransitionOverlayInput<'a> {
    pub theme: &'a ThemeConfig,
    pub brand_label: Option<&'a str>,
    pub tracks: &'a [OverlayTrackInfo],
    pub artwork_data_uris: &'a HashMap<TrackSlot, String>,
}

#[async_trait]
pub trait ThemeRepository: Send + Sync {
    async fn load_theme(&self, theme_id: &ThemeId) -> DomainResult<ThemeConfig>;
    async fn list_themes(&self) -> DomainResult<Vec<ThemeConfig>>;
}

fn is_valid_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}
