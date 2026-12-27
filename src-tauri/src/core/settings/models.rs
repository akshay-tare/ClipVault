use crate::contracts::dto::AppSettingsDto;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub consent_granted: bool,
    pub theme: String,
    pub density: String,
    pub reduced_motion: bool,
    pub launch_at_login: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub capture_text: bool,
    pub capture_images: bool,
    pub capture_files: bool,
    pub keep_duplicates: bool,
    pub skip_likely_credentials: bool,
    pub ignore_confidential_clipboard: bool,
    pub strict_exclusion: bool,
    pub retention_days: u32,
    pub max_items: u32,
    pub quota_mb: u32,
    pub max_text_bytes: u32,
    pub max_image_bytes: u32,
    pub trash_expiry_days: u32,
    pub shortcut_quick_paste: String,
    pub shortcut_history: String,
    pub shortcut_pin_current: String,
    pub shortcut_toggle_monitoring: String,
    pub revision: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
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
