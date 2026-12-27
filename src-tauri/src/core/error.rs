//! Core domain error definitions for ClipVault.
//!
//! Defines [`CoreError`] and the [`CoreResult`] alias used across the core and
//! storage layers. Errors are mapped to [`PublicError`] with stable
//! [`ErrorCode`]s and retry hints before crossing the IPC boundary to the UI.

use crate::contracts::error::{ErrorCode, PublicError};
use thiserror::Error;

/// Unified error type returned by ClipVault's domain and storage operations.
///
/// Each variant converts cleanly into a frontend-safe [`PublicError`] that
/// carries a machine-readable [`ErrorCode`] and indicates whether retrying may
/// succeed.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Caller supplied input that failed validation (not retryable).
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    /// User-supplied regex was empty, too long, or failed to compile (not retryable).
    #[error("Invalid regular expression: {0}")]
    InvalidRegex(String),
    /// Requested clipboard item, snippet, or record does not exist (not retryable).
    #[error("Item not found")]
    ItemNotFound,
    /// Operation requires user consent, a passphrase, or OS permission (not retryable).
    #[error("Permission required: {0}")]
    PermissionRequired(String),
    /// Vault has reached its configured storage quota (not retryable until space is freed).
    #[error("Storage quota exceeded")]
    QuotaExceeded,
    /// Underlying database, manifest, or filesystem operation failed (retryable).
    #[error("Storage unavailable: {0}")]
    Storage(String),
    /// Concurrent state change or uniqueness conflict occurred (retryable).
    #[error("Conflict: {0}")]
    Conflict(String),
    /// OS clipboard could not be read or written (retryable).
    #[error("Clipboard unavailable: {0}")]
    Clipboard(String),
    /// Requested feature or platform provider is not supported here (not retryable).
    #[error("Unsupported: {0}")]
    Unsupported(String),
}

impl From<CoreError> for PublicError {
    /// Converts an internal [`CoreError`] into a serialized [`PublicError`] for IPC.
    ///
    /// Transient infrastructure failures (`Storage`, `Conflict`, `Clipboard`)
    /// are marked `retryable = true`; user-input and policy errors are marked
    /// `retryable = false`.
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

/// Convenience result alias used throughout ClipVault's core and storage layers.
pub type CoreResult<T> = Result<T, CoreError>;
