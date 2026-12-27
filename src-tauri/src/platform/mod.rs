#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(target_os = "windows"))]
mod generic;

use crate::ports::platform::{
    ClipboardWatcher, FocusAdapter, PasteInputAdapter, PlatformCapabilitiesProvider,
};
use std::sync::Arc;

pub struct PlatformBundle {
    pub focus: Arc<dyn FocusAdapter>,
    pub input: Arc<dyn PasteInputAdapter>,
    pub capabilities: Arc<dyn PlatformCapabilitiesProvider>,
    pub watcher: Arc<dyn ClipboardWatcher>,
}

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
