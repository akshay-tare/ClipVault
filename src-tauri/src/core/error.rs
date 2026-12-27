use crate::contracts::error::{ErrorCode, PublicError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Invalid regular expression: {0}")]
    InvalidRegex(String),
    #[error("Item not found")]
    ItemNotFound,
    #[error("Permission required: {0}")]
    PermissionRequired(String),
    #[error("Storage quota exceeded")]
    QuotaExceeded,
    #[error("Storage unavailable: {0}")]
    Storage(String),
    #[error("Conflict: {0}")]
    Conflict(String),
    #[error("Clipboard unavailable: {0}")]
    Clipboard(String),
    #[error("Unsupported: {0}")]
    Unsupported(String),
}

impl From<CoreError> for PublicError {
    fn from(err: CoreError) -> Self {
        match err {
            CoreError::InvalidInput(msg) => PublicError::new(ErrorCode::InvalidInput, msg, false),
            CoreError::InvalidRegex(msg) => PublicError::new(ErrorCode::InvalidRegex, msg, false),
            CoreError::ItemNotFound => {
                PublicError::new(ErrorCode::ItemNotFound, "Item was not found.", false)
            }
            CoreError::PermissionRequired(msg) => {
                PublicError::new(ErrorCode::PermissionRequired, msg, false)
            }
            CoreError::QuotaExceeded => PublicError::new(
                ErrorCode::QuotaExceeded,
                "Storage quota reached. Free space or adjust retention limits.",
                false,
            ),
            CoreError::Storage(msg) => PublicError::new(ErrorCode::StorageUnavailable, msg, true),
            CoreError::Conflict(msg) => PublicError::new(ErrorCode::Conflict, msg, true),
            CoreError::Clipboard(msg) => {
                PublicError::new(ErrorCode::ClipboardUnavailable, msg, true)
            }
            CoreError::Unsupported(msg) => PublicError::new(ErrorCode::Unsupported, msg, false),
        }
    }
}

pub type CoreResult<T> = Result<T, CoreError>;
