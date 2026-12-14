#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use djcs_domain::{DomainError, DomainResult, Timestamp};
use serde::{Deserialize, Serialize};

pub const MIN_SYNC_OFFSET_MS: i32 = -120_000;
pub const MAX_SYNC_OFFSET_MS: i32 = 120_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    Manual,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSyncState {
    pub offset_ms: i32,
    pub mode: SyncMode,
    pub confidence: Option<f64>,
    pub updated_at: Timestamp,
}

/// Validates manual synchronization offset within +/- 120,000 ms.
pub fn validate_sync_offset_ms(offset_ms: i32) -> DomainResult<i32> {
    if !(MIN_SYNC_OFFSET_MS..=MAX_SYNC_OFFSET_MS).contains(&offset_ms) {
        return Err(DomainError::validation(format!(
            "Sync offset must be between {MIN_SYNC_OFFSET_MS}ms and {MAX_SYNC_OFFSET_MS}ms"
        )));
    }
    Ok(offset_ms)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioSyncTiming {
    /// Positive delay applied to master audio stream in milliseconds (>= 0).
    pub audio_delay_ms: u32,
    /// Positive seek position into master audio input in seconds (>= 0.0).
    pub audio_start_offset_seconds: f64,
}

/// Converts signed `offset_ms` into deterministic FFmpeg timing parameters.
///
/// - Positive `offset_ms`: delays master audio by `offset_ms` ms (`adelay`).
/// - Negative `offset_ms`: seeks into master audio by `|offset_ms| / 1000.0` seconds (`-ss`).
pub fn compute_audio_sync_timing(offset_ms: i32) -> DomainResult<AudioSyncTiming> {
    let valid = validate_sync_offset_ms(offset_ms)?;
    if valid >= 0 {
        Ok(AudioSyncTiming {
            audio_delay_ms: valid.unsigned_abs(),
            audio_start_offset_seconds: 0.0,
        })
    } else {
        Ok(AudioSyncTiming {
            audio_delay_ms: 0,
            audio_start_offset_seconds: f64::from(valid.unsigned_abs()) / 1000.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn valid_offsets_map_monotonically_without_simultaneous_delay_and_seek(
            offset_ms in MIN_SYNC_OFFSET_MS..=MAX_SYNC_OFFSET_MS
        ) {
            let timing = compute_audio_sync_timing(offset_ms).unwrap();
            if offset_ms >= 0 {
                prop_assert_eq!(timing.audio_delay_ms, offset_ms.unsigned_abs());
                prop_assert_eq!(timing.audio_start_offset_seconds, 0.0);
            } else {
                prop_assert_eq!(timing.audio_delay_ms, 0);
                let expected = f64::from(offset_ms.unsigned_abs()) / 1000.0;
                prop_assert!((timing.audio_start_offset_seconds - expected).abs() < 1e-9);
            }
        }

        #[test]
        fn out_of_range_offsets_are_always_rejected(
            below in i32::MIN..MIN_SYNC_OFFSET_MS,
            above in (MAX_SYNC_OFFSET_MS + 1)..=i32::MAX,
        ) {
            prop_assert!(compute_audio_sync_timing(below).is_err());
            prop_assert!(compute_audio_sync_timing(above).is_err());
        }
    }

    #[test]
    fn validates_boundaries_and_rejects_out_of_range() {
        assert_eq!(validate_sync_offset_ms(0).unwrap(), 0);
        assert_eq!(validate_sync_offset_ms(-120_000).unwrap(), -120_000);
        assert_eq!(validate_sync_offset_ms(120_000).unwrap(), 120_000);
        assert!(validate_sync_offset_ms(-120_001).is_err());
        assert!(validate_sync_offset_ms(120_001).is_err());
    }

    #[test]
    fn computes_deterministic_ffmpeg_timing() {
        assert_eq!(
            compute_audio_sync_timing(0).unwrap(),
            AudioSyncTiming {
                audio_delay_ms: 0,
                audio_start_offset_seconds: 0.0,
            }
        );

        assert_eq!(
            compute_audio_sync_timing(450).unwrap(),
            AudioSyncTiming {
                audio_delay_ms: 450,
                audio_start_offset_seconds: 0.0,
            }
        );

        let neg = compute_audio_sync_timing(-1250).unwrap();
        assert_eq!(neg.audio_delay_ms, 0);
        assert!((neg.audio_start_offset_seconds - 1.25).abs() < f64::EPSILON);
    }
}
