//! Event names and payloads emitted from Rust to WebView windows.
//!
//! ClipVault uses a revision-only invalidation pattern: events announce *that*
//! data changed (along with a monotonic revision number) so the UI can re-fetch
//! only what it needs, without ever broadcasting raw clipboard contents over
//! IPC event channels.

use serde::{Deserialize, Serialize};

/// Revision-only invalidation events emitted to WebViews.
/// Never include raw clipboard content in event broadcasts.
/// Event name emitted when clipboard history items, pins, favorites, or tags change.
pub const EVENT_HISTORY_CHANGED: &str = "history:changed";
/// Event name emitted when monitoring state changes (pause, private mode, lock, or errors).
pub const EVENT_MONITORING_CHANGED: &str = "monitoring:changed";
/// Event name emitted when user settings are updated.
pub const EVENT_SETTINGS_CHANGED: &str = "settings:changed";

/// Payload sent with revision-only invalidation events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionEvent {
    pub revision: u64,
    pub reason: String,
}
