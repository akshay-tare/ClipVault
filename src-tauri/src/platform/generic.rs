//! Cross-platform fallback adapters used on non-Windows operating systems.
//!
//! Provides degraded polling-based clipboard watching and safe no-op/error
//! stubs for Windows-specific features (source app identification, focus
//! restoration, and synthetic paste input) so ClipVault still compiles and runs.

use crate::contracts::dto::{CapabilityInfoDto, CapabilityStatus, PlatformCapabilitiesDto};
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::error::{CoreError, CoreResult};
use crate::platform::PlatformBundle;
use crate::ports::platform::{
    ClipboardWatcher, FocusAdapter, FocusTarget, PasteInputAdapter, PlatformCapabilitiesProvider,
};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Fallback [`ClipboardWatcher`] that periodically sleeps to trigger polling via `arboard`.
struct PollingWatcher;

impl ClipboardWatcher for PollingWatcher {
    /// Sleeps for up to `timeout_ms` (capped at 350 ms) and returns `true` so the worker polls.
    fn wait_for_change(&self, timeout_ms: u64) -> bool {
        thread::sleep(Duration::from_millis(timeout_ms.min(350)));
        true
    }

    /// Always returns `None` because no native OS clipboard sequence counter is available.
    fn sequence_number(&self) -> Option<u32> {
        None
    }
}

/// No-op [`FocusAdapter`] for platforms without native window-focus integration.
struct GenericFocusAdapter;
/// Fallback [`PasteInputAdapter`] that instructs the user to paste manually.
struct GenericInputAdapter;
/// [`PlatformCapabilitiesProvider`] reporting degraded/unavailable native features.
struct GenericCapabilities;

impl FocusAdapter for GenericFocusAdapter {
    /// Returns `None` because foreground window capture is not implemented on this platform.
    fn capture_foreground_target(&self) -> Option<FocusTarget> {
        None
    }

    /// Returns `None` because source application lookup requires platform-native APIs.
    fn get_foreground_source_app(&self) -> Option<SourceAppInfo> {
        None
    }

    /// Always returns `Ok(false)` since no window handle can be restored.
    fn restore_target(&self, _target: &FocusTarget) -> CoreResult<bool> {
        Ok(false)
    }
}

impl PasteInputAdapter for GenericInputAdapter {
    /// Returns [`CoreError::Unsupported`] so callers fall back to leaving content on the clipboard.
    fn send_paste_shortcut(&self) -> CoreResult<()> {
        Err(CoreError::Unsupported(
            "Direct paste is not yet enabled on this platform. Content has been copied for manual paste.".to_string(),
        ))
    }
}

impl PlatformCapabilitiesProvider for GenericCapabilities {
    /// Reports the OS name, session type (e.g. `XDG_SESSION_TYPE` on Linux), and degraded capabilities.
    fn capabilities(&self) -> PlatformCapabilitiesDto {
        let os = std::env::consts::OS.to_string();
        let session = if cfg!(target_os = "linux") {
            std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".to_string())
        } else {
            "native".to_string()
        };

        PlatformCapabilitiesDto {
            os,
            session,
            capture: CapabilityInfoDto {
                status: CapabilityStatus::Degraded,
                note: "Polling-based local clipboard capture via arboard.".to_string(),
            },
            source_app: CapabilityInfoDto {
                status: CapabilityStatus::Unavailable,
                note: "Source app identification requires platform-native adapter.".to_string(),
            },
            global_shortcuts: CapabilityInfoDto {
                status: CapabilityStatus::Degraded,
                note: "Depends on OS permission / compositor support.".to_string(),
            },
            focus_recovery: CapabilityInfoDto {
                status: CapabilityStatus::Unavailable,
                note: "Uses copy + manual paste fallback.".to_string(),
            },
            auto_paste: CapabilityInfoDto {
                status: CapabilityStatus::Unavailable,
                note: "Automatic paste requires Accessibility/input permissions on this OS."
                    .to_string(),
            },
        }
    }
}

/// Constructs a [`PlatformBundle`] wired to the generic cross-platform fallback adapters.
pub fn create_generic_platform() -> PlatformBundle {
    PlatformBundle {
        focus: Arc::new(GenericFocusAdapter),
        input: Arc::new(GenericInputAdapter),
        capabilities: Arc::new(GenericCapabilities),
        watcher: Arc::new(PollingWatcher),
    }
}
