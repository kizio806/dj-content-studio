use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DomainErrorCode {
    ValidationError,
    NotFound,
    Conflict,
    PayloadTooLarge,
    UnsupportedMedia,
    MediaProcessingError,
    PathTraversalError,
    Cancelled,
    InternalError,
}

#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct DomainError {
    pub code: DomainErrorCode,
    pub message: String,
    pub details: Option<String>,
    pub recoverable: bool,
}

impl DomainError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::ValidationError,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::NotFound,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::Conflict,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn payload_too_large(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::PayloadTooLarge,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn unsupported_media(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::UnsupportedMedia,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn media_processing(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::MediaProcessingError,
            message: message.into(),
            details: None,
            recoverable: false,
        }
    }

    pub fn path_traversal(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::PathTraversalError,
            message: message.into(),
            details: None,
            recoverable: false,
        }
    }

    pub fn cancelled(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::Cancelled,
            message: message.into(),
            details: None,
            recoverable: true,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            code: DomainErrorCode::InternalError,
            message: message.into(),
            details: None,
            recoverable: false,
        }
    }

    #[must_use]
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    #[must_use]
    pub fn with_recoverable(mut self, recoverable: bool) -> Self {
        self.recoverable = recoverable;
        self
    }
}

pub type DomainResult<T> = Result<T, DomainError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_error_variants_with_expected_codes() {
        let err = DomainError::validation("bad input").with_details("field=name");
        assert_eq!(err.code, DomainErrorCode::ValidationError);
        assert_eq!(err.message, "bad input");
        assert_eq!(err.details.as_deref(), Some("field=name"));
        assert!(err.recoverable);

        assert_eq!(
            DomainError::not_found("missing").code,
            DomainErrorCode::NotFound
        );
        assert_eq!(
            DomainError::conflict("busy").code,
            DomainErrorCode::Conflict
        );
        assert_eq!(
            DomainError::payload_too_large("too big").code,
            DomainErrorCode::PayloadTooLarge
        );
        assert_eq!(
            DomainError::unsupported_media("bad codec").code,
            DomainErrorCode::UnsupportedMedia
        );
        assert_eq!(
            DomainError::media_processing("ffmpeg failed").code,
            DomainErrorCode::MediaProcessingError
        );
        assert_eq!(
            DomainError::path_traversal("escape").code,
            DomainErrorCode::PathTraversalError
        );
        assert_eq!(
            DomainError::cancelled("stopped").code,
            DomainErrorCode::Cancelled
        );
        assert_eq!(
            DomainError::internal("db down").code,
            DomainErrorCode::InternalError
        );
    }
}
