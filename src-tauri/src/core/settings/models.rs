//! Domain model for ClipVault application settings.
//!
//! Defines [`AppSettings`] with safe, privacy-first defaults (consent starts
//! `false`, credential skipping and confidential clipboard ignoring start
//! `true`) and lossless conversions to and from [`AppSettingsDto`].

use crate::contracts::dto::AppSettingsDto;
use serde::{Deserialize, Serialize};

/// Complete set of user-configurable ClipVault preferences and limits.
///
/// Serialized in `camelCase` with `#[serde(default)]` so older persisted JSON
/// blobs remain forward-compatible when new fields are introduced.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    /// Whether the user has explicitly consented to clipboard history capture.
    pub consent_granted: bool,
    /// UI color theme (`"dark"`, `"light"`, or `"system"`).
    pub theme: String,
    /// List layout density (`"compact"` or `"comfortable"`).
    pub density: String,
    /// Whether UI animations should be minimized for accessibility.
    pub reduced_motion: bool,
    /// Whether ClipVault should launch automatically on OS login.
    pub launch_at_login: bool,
    /// Whether the main window starts hidden in the tray on launch.
    pub start_minimized: bool,
    /// Whether closing the window hides to the system tray instead of quitting.
    pub close_to_tray: bool,
    /// Enable capturing text clipboard payloads.
    pub capture_text: bool,
    /// Enable capturing PNG image clipboard payloads.
    pub capture_images: bool,
    /// Enable capturing copied file path references.
    pub capture_files: bool,
    /// When `false`, identical copies deduplicate instead of creating new rows.
    pub keep_duplicates: bool,
    /// Skip text that matches best-effort credential/secret patterns.
    pub skip_likely_credentials: bool,
    /// Skip items marked confidential/concealed by the OS clipboard.
    pub ignore_confidential_clipboard: bool,
    /// When `true` and exclusions exist, skip captures whose source app is unknown.
    pub strict_exclusion: bool,
    /// Number of days to retain non-pinned history items.
    pub retention_days: u32,
    /// Maximum number of stored history items before pruning.
    pub max_items: u32,
    /// Total vault storage quota in megabytes.
    pub quota_mb: u32,
    /// Maximum accepted size of a single text capture in bytes.
    pub max_text_bytes: u32,
    /// Maximum accepted size of a single image capture in bytes.
    pub max_image_bytes: u32,
    /// Number of days deleted items stay in trash before permanent removal.
    pub trash_expiry_days: u32,
    /// Global shortcut that opens the quick-paste palette.
    pub shortcut_quick_paste: String,
    /// Global shortcut that opens the main history window.
    pub shortcut_history: String,
    /// Global shortcut that pins the current clipboard item.
    pub shortcut_pin_current: String,
    /// Global shortcut that toggles clipboard monitoring on or off.
    pub shortcut_toggle_monitoring: String,
    /// Monotonic revision counter used for optimistic concurrency checks.
    pub revision: u64,
}

impl Default for AppSettings {
    /// Returns privacy-first defaults with platform-appropriate shortcut modifiers.
    fn default() -> Self {
        // Use CmdOrCtrl on macOS so shortcuts feel native; Ctrl+Shift elsewhere.
        #[cfg(target_os = "macos")]
        let mod_prefix = "CmdOrCtrl+Shift";
        #[cfg(not(target_os = "macos"))]
        let mod_prefix = "Ctrl+Shift";

        Self {
            consent_granted: false,
            theme: "dark".to_string(),
            density: "comfortable".to_string(),
            reduced_motion: false,
            launch_at_login: false,
            start_minimized: false,
            close_to_tray: true,
            capture_text: true,
            capture_images: true,
            capture_files: true,
            keep_duplicates: false,
            skip_likely_credentials: true,
            ignore_confidential_clipboard: true,
            strict_exclusion: false,
            retention_days: 30,
            max_items: 10_000,
            quota_mb: 1024,
            max_text_bytes: 2 * 1024 * 1024,
            max_image_bytes: 25 * 1024 * 1024,
            trash_expiry_days: 7,
            shortcut_quick_paste: format!("{mod_prefix}+Space"),
            shortcut_history: format!("{mod_prefix}+H"),
            shortcut_pin_current: format!("{mod_prefix}+P"),
            shortcut_toggle_monitoring: format!("{mod_prefix}+X"),
            revision: 1,
        }
    }
}

impl AppSettings {
    /// Converts this domain model into its IPC data-transfer representation.
    pub fn to_dto(&self) -> AppSettingsDto {
        AppSettingsDto {
            consent_granted: self.consent_granted,
            theme: self.theme.clone(),
            density: self.density.clone(),
            reduced_motion: self.reduced_motion,
            launch_at_login: self.launch_at_login,
            start_minimized: self.start_minimized,
            close_to_tray: self.close_to_tray,
            capture_text: self.capture_text,
            capture_images: self.capture_images,
            capture_files: self.capture_files,
            keep_duplicates: self.keep_duplicates,
            skip_likely_credentials: self.skip_likely_credentials,
            ignore_confidential_clipboard: self.ignore_confidential_clipboard,
            strict_exclusion: self.strict_exclusion,
            retention_days: self.retention_days,
            max_items: self.max_items,
            quota_mb: self.quota_mb,
            max_text_bytes: self.max_text_bytes,
            max_image_bytes: self.max_image_bytes,
            trash_expiry_days: self.trash_expiry_days,
            shortcut_quick_paste: self.shortcut_quick_paste.clone(),
            shortcut_history: self.shortcut_history.clone(),
            shortcut_pin_current: self.shortcut_pin_current.clone(),
            shortcut_toggle_monitoring: self.shortcut_toggle_monitoring.clone(),
            revision: self.revision,
        }
    }

    /// Reconstructs an [`AppSettings`] domain model from an [`AppSettingsDto`].
    pub fn from_dto(dto: &AppSettingsDto) -> Self {
        Self {
            consent_granted: dto.consent_granted,
            theme: dto.theme.clone(),
            density: dto.density.clone(),
            reduced_motion: dto.reduced_motion,
            launch_at_login: dto.launch_at_login,
            start_minimized: dto.start_minimized,
            close_to_tray: dto.close_to_tray,
            capture_text: dto.capture_text,
            capture_images: dto.capture_images,
            capture_files: dto.capture_files,
            keep_duplicates: dto.keep_duplicates,
            skip_likely_credentials: dto.skip_likely_credentials,
            ignore_confidential_clipboard: dto.ignore_confidential_clipboard,
            strict_exclusion: dto.strict_exclusion,
            retention_days: dto.retention_days,
            max_items: dto.max_items,
            quota_mb: dto.quota_mb,
            max_text_bytes: dto.max_text_bytes,
            max_image_bytes: dto.max_image_bytes,
            trash_expiry_days: dto.trash_expiry_days,
            shortcut_quick_paste: dto.shortcut_quick_paste.clone(),
            shortcut_history: dto.shortcut_history.clone(),
            shortcut_pin_current: dto.shortcut_pin_current.clone(),
            shortcut_toggle_monitoring: dto.shortcut_toggle_monitoring.clone(),
            revision: dto.revision,
        }
    }
}
