//! Structured error contract returned across the Tauri IPC boundary.
//!
//! Converts internal errors into predictable, machine-readable [`ErrorCode`]
//! values and human-friendly messages so the frontend can handle retries and
//! display clear feedback without inspecting raw Rust error types.

use serde::{Deserialize, Serialize};

/// Machine-readable error categories exposed to the frontend UI.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum ErrorCode {
    InvalidInput,
    InvalidRegex,
    ItemNotFound,
    PermissionRequired,
    QuotaExceeded,
    StorageUnavailable,
    Conflict,
    ClipboardUnavailable,
    Unsupported,
    Internal,
}

/// Serializable error envelope returned by Tauri commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
    pub request_id: Option<String>,
}

impl PublicError {
    /// Creates a new [`PublicError`] with no attached `request_id`.
    ///
    /// Inputs:
    /// - `code`: categorical [`ErrorCode`].
    /// - `message`: user-facing explanation string.
    /// - `retryable`: whether the caller may safely retry the operation.
    pub fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
            request_id: None,
        }
    }

    /// Attaches an optional correlation `request_id` to this error and returns it.
    pub fn with_request_id(mut self, request_id: Option<String>) -> Self {
        self.request_id = request_id;
        self
    }
}
