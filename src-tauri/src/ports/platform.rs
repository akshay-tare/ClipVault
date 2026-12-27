//! Trait interfaces for OS-specific clipboard, focus, paste, and capability hooks.
//!
//! Concrete implementations live in `crate::platform::windows` (native Win32)
//! and `crate::platform::generic` (cross-platform fallback).

use crate::contracts::dto::PlatformCapabilitiesDto;
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::error::CoreResult;

/// Opaque reference to a previously focused OS window (for example, a Win32 `HWND`).
#[derive(Debug, Clone)]
pub struct FocusTarget {
    /// Platform-specific numeric window handle cast to `usize` for `Send + Sync` storage.
    pub handle: usize,
}

/// Captures, identifies, and restores foreground application window focus.
pub trait FocusAdapter: Send + Sync {
    /// Captures the currently focused window so Quick Paste can return focus later.
    fn capture_foreground_target(&self) -> Option<FocusTarget>;
    /// Returns best-effort metadata about the application currently in the foreground.
    fn get_foreground_source_app(&self) -> Option<SourceAppInfo>;
    /// Attempts to restore focus to a previously captured [`FocusTarget`].
    ///
    /// Outputs: `Ok(true)` if focus was restored, `Ok(false)` if the window is gone or refused.
    fn restore_target(&self, target: &FocusTarget) -> CoreResult<bool>;
}

/// Synthesizes a paste keyboard shortcut (`Ctrl+V`) into the active target window.
pub trait PasteInputAdapter: Send + Sync {
    /// Dispatches the platform paste shortcut, or returns an error if unsupported/blocked.
    fn send_paste_shortcut(&self) -> CoreResult<()>;
}

/// Reports which OS integrations are supported, degraded, or unavailable at runtime.
pub trait PlatformCapabilitiesProvider: Send + Sync {
    /// Returns a [`PlatformCapabilitiesDto`] describing the current OS and session.
    fn capabilities(&self) -> PlatformCapabilitiesDto;
}

/// Event-driven or polling clipboard change listener.
///
/// Implementations wake [`wait_for_change`](Self::wait_for_change) when an OS
/// clipboard update is observed or the timeout expires.
pub trait ClipboardWatcher: Send + Sync {
    /// Blocks up to `timeout_ms` waiting for a clipboard change notification.
    ///
    /// Outputs: `true` if a change event (or fallback poll tick) occurred, `false` on timeout.
    fn wait_for_change(&self, timeout_ms: u64) -> bool;
    /// Returns the OS clipboard sequence counter when available, for cheap no-op checks.
    fn sequence_number(&self) -> Option<u32>;
    /// Returns `true` if the current clipboard payload is marked confidential/excluded by its source app.
    fn is_confidential(&self) -> bool {
        false
    }
    /// Reads copied file paths (such as Windows `CF_HDROP`) from the clipboard when present.
    fn read_file_references(&self) -> Option<Vec<String>> {
        None
    }
}
