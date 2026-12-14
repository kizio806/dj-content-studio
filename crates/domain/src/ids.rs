use crate::error::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProjectId(Uuid);

impl ProjectId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    #[must_use]
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let uuid = Uuid::parse_str(raw.trim())
            .map_err(|_| DomainError::validation("Invalid project ID format (expected UUID)"))?;
        Ok(Self(uuid))
    }

    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for ProjectId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FolderId(Uuid);

impl FolderId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    #[must_use]
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let uuid = Uuid::parse_str(raw.trim())
            .map_err(|_| DomainError::validation("Invalid folder ID format (expected UUID)"))?;
        Ok(Self(uuid))
    }

    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for FolderId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for FolderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RenderJobId(Uuid);

impl RenderJobId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    #[must_use]
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let uuid = Uuid::parse_str(raw.trim())
            .map_err(|_| DomainError::validation("Invalid render job ID format (expected UUID)"))?;
        Ok(Self(uuid))
    }

    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for RenderJobId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RenderJobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThemeId(String);

impl ThemeId {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || !trimmed
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(DomainError::validation(
                "Invalid theme identifier: use lowercase letters, digits, and hyphens",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ThemeId {
    fn default() -> Self {
        Self("default".to_string())
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TrackSlot {
    Slot1 = 1,
    Slot2 = 2,
}

impl TrackSlot {
    pub fn from_u8(slot: u8) -> DomainResult<Self> {
        match slot {
            1 => Ok(Self::Slot1),
            2 => Ok(Self::Slot2),
            _ => Err(DomainError::validation("Track slot must be 1 or 2")),
        }
    }

    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Slot1 => 1,
            Self::Slot2 => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_project_and_job_uuids() {
        let id = ProjectId::new();
        let parsed = ProjectId::parse(&id.to_string()).expect("uuid parses");
        assert_eq!(id, parsed);
        assert!(ProjectId::parse("not-a-uuid").is_err());
        assert!(ProjectId::parse("../escape").is_err());

        let job = RenderJobId::new();
        assert_eq!(
            RenderJobId::parse(&job.to_string()).expect("job uuid parses"),
            job
        );
        assert!(RenderJobId::parse("bad").is_err());
    }

    #[test]
    fn validates_theme_ids_strictly() {
        assert_eq!(ThemeId::default().as_str(), "default");
        assert_eq!(
            ThemeId::parse("club-contrast").expect("valid").as_str(),
            "club-contrast"
        );
        assert!(ThemeId::parse("../secret").is_err());
        assert!(ThemeId::parse("CLUB_CONTRAST").is_err());
        assert!(ThemeId::parse("").is_err());
    }

    #[test]
    fn validates_folder_uuids() {
        let folder = FolderId::new();
        assert_eq!(
            FolderId::parse(&folder.to_string()).expect("folder uuid parses"),
            folder
        );
        assert!(FolderId::parse("invalid-folder").is_err());
    }

    #[test]
    fn validates_track_slots() {
        assert_eq!(TrackSlot::from_u8(1).expect("slot 1"), TrackSlot::Slot1);
        assert_eq!(TrackSlot::from_u8(2).expect("slot 2"), TrackSlot::Slot2);
        assert!(TrackSlot::from_u8(0).is_err());
        assert!(TrackSlot::from_u8(3).is_err());
    }
}
