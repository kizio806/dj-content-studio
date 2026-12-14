#![allow(clippy::unwrap_used, clippy::expect_used)]

use djcs_domain::{ProjectId, RenderJobId, ThemeId, Timestamp, TrackSlot};
use proptest::prelude::*;

proptest! {
    #[test]
    fn parses_any_generated_uuid_roundtrip(_seed in 0_u32..1000) {
        let pid = ProjectId::new();
        let pid_str = pid.to_string();
        prop_assert_eq!(ProjectId::parse(&pid_str).unwrap(), pid);

        let jid = RenderJobId::new();
        let jid_str = jid.to_string();
        prop_assert_eq!(RenderJobId::parse(&jid_str).unwrap(), jid);
    }

    #[test]
    fn theme_id_accepts_lowercase_kebab_and_rejects_traversal(raw in "[a-z0-9-]{1,40}") {
        prop_assert!(ThemeId::parse(&raw).is_ok());
    }

    #[test]
    fn rejects_invalid_theme_ids_containing_separators(raw in ".*[/\\\\.].*") {
        prop_assert!(ThemeId::parse(&raw).is_err());
    }

    #[test]
    fn track_slot_rejects_values_outside_one_and_two(slot in 3_u8..=u8::MAX) {
        prop_assert!(TrackSlot::from_u8(slot).is_err());
    }
}

#[test]
fn timestamp_roundtrip_and_zero_slot_rejected() {
    assert!(TrackSlot::from_u8(0).is_err());
    let now = Timestamp::now();
    let s = now.to_rfc3339();
    let parsed = Timestamp::parse_rfc3339(&s).unwrap();
    assert_eq!(parsed.to_rfc3339(), s);
}
