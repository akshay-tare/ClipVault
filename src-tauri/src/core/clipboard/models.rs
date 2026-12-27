//! Data models for clipboard capture and classification in ClipVault.
//!
//! Defines the structs and enums passed from the platform clipboard watcher
//! through the privacy gate and classifier before being persisted in storage.

use crate::contracts::dto::FormatKind;

/// Identifying metadata for the application that owned the clipboard at capture time.
#[derive(Debug, Clone)]
pub struct SourceAppInfo {
    /// Operating system identifier (e.g., `"windows"`, `"macos"`).
    pub platform: String,
    /// Stable platform-specific app identifier (e.g., executable path or bundle ID).
    pub app_key: String,
    /// Human-readable application name shown in history and privacy exclusions.
    pub display_name: String,
}

/// Raw content read from the system clipboard before classification or persistence.
#[derive(Debug, Clone)]
pub enum CapturedPayload {
    /// Plain UTF-8 text content.
    Text(String),
    /// PNG-encoded image bytes along with decoded pixel dimensions.
    ImagePng {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
    },
    /// List of filesystem paths copied from a file manager.
    FileReferences(Vec<String>),
}

/// An unclassified clipboard capture bundled with source metadata and OS privacy flags.
#[derive(Debug, Clone)]
pub struct CaptureCandidate {
    /// The raw clipboard payload to inspect and potentially store.
    pub payload: CapturedPayload,
    /// Originating application info, or `None` if the OS could not identify it.
    pub source_app: Option<SourceAppInfo>,
    /// True when the OS clipboard format marked this item as confidential/concealed.
    pub is_confidential: bool,
}

/// A capture after classification, hashing, preview generation, and sensitivity checks.
///
/// Ready to be evaluated by automation rules and persisted into the encrypted vault.
#[derive(Debug, Clone)]
pub struct ClassifiedCapture {
    /// Detected logical format (text, URL, email, code, image, file, etc.).
    pub format_kind: FormatKind,
    /// Short single-line title derived from the content for list rows.
    pub title: String,
    /// Compact multi-line summary snippet for preview rendering.
    pub preview_text: String,
    /// MIME type associated with the stored payload.
    pub mime_type: String,
    /// Versioned BLAKE3 hash used for exact-content deduplication.
    pub payload_hash: String,
    /// Raw payload size in bytes.
    pub size_bytes: i64,
    /// Character count for text payloads (0 for binary images).
    pub char_count: i64,
    /// True if best-effort secret detection flagged this capture as sensitive.
    pub is_sensitive: bool,
    /// Original unmodified text payload, when applicable.
    pub text_value: Option<String>,
    /// Original PNG image bytes, when applicable.
    pub image_bytes: Option<Vec<u8>>,
    /// Image width in pixels, when applicable.
    pub image_width: Option<i64>,
    /// Image height in pixels, when applicable.
    pub image_height: Option<i64>,
}
