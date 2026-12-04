use serde::{Serialize, Serializer};
use thiserror::Error;

/// Errors crossing the Rust -> frontend boundary.
///
/// Serialized as a plain string so the UI can display a useful message without
/// leaking internal paths, stack traces or implementation details.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AppError {
    #[error("Invalid repository path: {0}")]
    InvalidPath(String),

    #[error("Repository not found: {0}")]
    NotFound(String),

    #[error("Not a directory: {0}")]
    NotADirectory(String),

    #[error("Analysis failed: {0}")]
    Scan(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
