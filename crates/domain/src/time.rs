use crate::error::{DomainError, DomainResult};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    #[must_use]
    pub fn now() -> Self {
        Self(Utc::now())
    }

    #[must_use]
    pub const fn from_utc(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    pub fn parse_rfc3339(raw: &str) -> DomainResult<Self> {
        let parsed = DateTime::parse_from_rfc3339(raw)
            .map_err(|_| DomainError::validation("Invalid RFC3339 timestamp"))?;
        Ok(Self(parsed.with_timezone(&Utc)))
    }

    #[must_use]
    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339_opts(SecondsFormat::Millis, true)
    }

    #[must_use]
    pub const fn as_utc(&self) -> &DateTime<Utc> {
        &self.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_rfc3339())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_rfc3339() {
        let ts = Timestamp::parse_rfc3339("2026-12-11T12:00:00.000Z").expect("valid timestamp");
        assert_eq!(ts.to_rfc3339(), "2026-12-11T12:00:00.000Z");
        assert!(Timestamp::parse_rfc3339("invalid").is_err());
    }
}
