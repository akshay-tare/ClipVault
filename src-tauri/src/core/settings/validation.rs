//! Validation rules for ClipVault [`AppSettings`].
//!
//! Enforces safe ranges on storage limits, retention windows, UI enums, and
//! uniqueness of global keyboard shortcuts before settings are saved.

use crate::core::error::{CoreError, CoreResult};
use crate::core::settings::models::AppSettings;
use std::collections::HashSet;

/// Validates all fields of `settings` before persisting them.
///
/// Checks enum allowlists (`theme`, `density`), numeric bounds for retention,
/// item count, quota, payload sizes, and trash expiry, and ensures all four
/// global shortcuts are non-empty and mutually distinct (case-insensitive).
///
/// # Errors
/// Returns [`CoreError::InvalidInput`] describing the first violated rule.
pub fn validate_settings(settings: &AppSettings) -> CoreResult<()> {
    if !matches!(settings.theme.as_str(), "dark" | "light" | "system") {
        return Err(CoreError::InvalidInput(
            "Theme must be dark, light, or system.".to_string(),
        ));
    }
    if !matches!(settings.density.as_str(), "compact" | "comfortable") {
        return Err(CoreError::InvalidInput(
            "Density must be compact or comfortable.".to_string(),
        ));
    }
    if settings.retention_days == 0 || settings.retention_days > 3650 {
        return Err(CoreError::InvalidInput(
            "Retention days must be between 1 and 3650.".to_string(),
        ));
    }
    if settings.max_items < 10 || settings.max_items > 500_000 {
        return Err(CoreError::InvalidInput(
            "Max items must be between 10 and 500,000.".to_string(),
        ));
    }
    if settings.quota_mb < 16 || settings.quota_mb > 102_400 {
        return Err(CoreError::InvalidInput(
            "Storage quota must be between 16 MB and 100 GB.".to_string(),
        ));
    }
    if settings.max_text_bytes < 1024 || settings.max_text_bytes > 20 * 1024 * 1024 {
        return Err(CoreError::InvalidInput(
            "Max text size must be between 1 KB and 20 MB.".to_string(),
        ));
    }
    if settings.max_image_bytes < 64 * 1024 || settings.max_image_bytes > 100 * 1024 * 1024 {
        return Err(CoreError::InvalidInput(
            "Max image size must be between 64 KB and 100 MB.".to_string(),
        ));
    }
    if settings.trash_expiry_days == 0 || settings.trash_expiry_days > 365 {
        return Err(CoreError::InvalidInput(
            "Trash expiry must be between 1 and 365 days.".to_string(),
        ));
    }

    // Normalize whitespace and casing so "Ctrl+Shift+H" and "ctrl+shift+h" collide properly.
    let bindings = [
        &settings.shortcut_quick_paste,
        &settings.shortcut_history,
        &settings.shortcut_pin_current,
        &settings.shortcut_toggle_monitoring,
    ];
    let mut seen = HashSet::new();
    for binding in bindings {
        let normalized = binding.trim().to_lowercase();
        if normalized.is_empty() {
            return Err(CoreError::InvalidInput(
                "Shortcut bindings cannot be empty.".to_string(),
            ));
        }
        if !seen.insert(normalized) {
            return Err(CoreError::InvalidInput(
                "Each global shortcut must use a unique key combination.".to_string(),
            ));
        }
    }

    Ok(())
}
