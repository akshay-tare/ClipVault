use crate::contracts::dto::PlatformCapabilitiesDto;
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::error::CoreResult;

#[derive(Debug, Clone)]
pub struct FocusTarget {
    pub handle: usize,
}

pub trait FocusAdapter: Send + Sync {
    fn capture_foreground_target(&self) -> Option<FocusTarget>;
    fn get_foreground_source_app(&self) -> Option<SourceAppInfo>;
    fn restore_target(&self, target: &FocusTarget) -> CoreResult<bool>;
}

pub trait PasteInputAdapter: Send + Sync {
    fn send_paste_shortcut(&self) -> CoreResult<()>;
}

pub trait PlatformCapabilitiesProvider: Send + Sync {
    fn capabilities(&self) -> PlatformCapabilitiesDto;
}

/// Event-driven or polling clipboard change listener.
/// Calls `on_change` whenever an OS clipboard update is observed.
pub trait ClipboardWatcher: Send + Sync {
    fn wait_for_change(&self, timeout_ms: u64) -> bool;
    fn sequence_number(&self) -> Option<u32>;
    fn is_confidential(&self) -> bool {
        false
    }
    fn read_file_references(&self) -> Option<Vec<String>> {
        None
    }
}
