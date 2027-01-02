//! Typed domain and storage errors for the cloud push bounded context.

use std::fmt;

/// Error category mapped to an HTTP problem status by route adapters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushErrorKind {
    /// Invalid input or contract violation.
    BadRequest,
    /// Missing or invalid credentials.
    Unauthorized,
    /// Authenticated principal is not allowed to perform the operation.
    Forbidden,
    /// Resource does not exist in the caller's scope.
    NotFound,
    /// Resource state conflict or duplicate unique value.
    Conflict,
    /// Rate limit or quota exceeded.
    TooManyRequests,
    /// Storage or provider dependency is unavailable.
    Unavailable,
    /// Unexpected internal failure.
    Internal,
}

/// Safe cloud push error carrying a stable category and message.
#[derive(Clone, Debug)]
pub struct PushError {
    kind: PushErrorKind,
    message: String,
}

impl PushError {
    /// Creates an error with an explicit category.
    #[must_use]
    pub fn new(kind: PushErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// Invalid command or payload.
    #[must_use]
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::BadRequest, message)
    }

    /// Missing or invalid credential.
    #[must_use]
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::Unauthorized, message)
    }

    /// Operation is not allowed for this credential or resource.
    #[must_use]
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::Forbidden, message)
    }

    /// Resource was not found inside the caller's scope.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::NotFound, message)
    }

    /// Duplicate or conflicting state.
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::Conflict, message)
    }

    /// Rate limit or quota exceeded.
    #[must_use]
    pub fn too_many_requests(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::TooManyRequests, message)
    }

    /// Storage or provider dependency failed.
    #[must_use]
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::Unavailable, message)
    }

    /// Internal failure that must not expose implementation detail.
    #[must_use]
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(PushErrorKind::Internal, message)
    }

    /// Returns the stable error category.
    #[must_use]
    pub fn kind(&self) -> PushErrorKind {
        self.kind
    }

    /// Returns the safe operator-facing message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PushError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for PushError {}

/// Validates the cloud push environment vocabulary.
///
/// # Errors
///
/// Returns a bad-request error for any value outside
/// `development`, `test`, and `production`.
pub fn validate_environment(value: &str) -> Result<(), PushError> {
    match value.trim() {
        "development" | "test" | "production" => Ok(()),
        other => Err(PushError::bad_request(format!(
            "environment must be one of: development, test, production (found `{other}`)"
        ))),
    }
}
