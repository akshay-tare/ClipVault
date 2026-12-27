//! Platform adapter selection and bundle assembly for ClipVault.
//!
//! At compile time, this module picks the native Win32 implementation on Windows
//! or the cross-platform polling fallback everywhere else, exposing them behind
//! a single [`PlatformBundle`] of trait objects defined in `crate::ports::platform`.

#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(target_os = "windows"))]
mod generic;

use crate::ports::platform::{
    ClipboardWatcher, FocusAdapter, PasteInputAdapter, PlatformCapabilitiesProvider,
};
use std::sync::Arc;

/// Collection of platform-specific adapter trait objects used by [`crate::app::state::AppState`].
pub struct PlatformBundle {
    /// Foreground window capture, source-app lookup, and focus restoration adapter.
    pub focus: Arc<dyn FocusAdapter>,
    /// Synthetic paste shortcut (`Ctrl+V`) dispatcher.
    pub input: Arc<dyn PasteInputAdapter>,
    /// Runtime OS capability reporter shown in settings/diagnostics.
    pub capabilities: Arc<dyn PlatformCapabilitiesProvider>,
    /// Clipboard change notification watcher (event-driven on Windows, polling elsewhere).
    pub watcher: Arc<dyn ClipboardWatcher>,
}

/// Builds the [`PlatformBundle`] appropriate for the current target operating system.
///
/// Outputs: native Win32 adapters on Windows; generic fallback adapters on other OSes.
pub fn create_platform() -> PlatformBundle {
    #[cfg(target_os = "windows")]
    {
        windows::create_windows_platform()
    }
    #[cfg(not(target_os = "windows"))]
    {
        generic::create_generic_platform()
    }
}
