use serde::{Deserialize, Serialize};

/// Revision-only invalidation events emitted to WebViews.
/// Never include raw clipboard content in event broadcasts.
pub const EVENT_HISTORY_CHANGED: &str = "history:changed";
pub const EVENT_MONITORING_CHANGED: &str = "monitoring:changed";
pub const EVENT_SETTINGS_CHANGED: &str = "settings:changed";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionEvent {
    pub revision: u64,
    pub reason: String,
}
