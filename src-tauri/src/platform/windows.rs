//! Native Win32 platform adapter implementation for ClipVault.
//!
//! Provides:
//! - Event-driven clipboard watching via a hidden message-only window and `WM_CLIPBOARDUPDATE`.
//! - Confidential payload detection (`ExcludeClipboardContentFromMonitorProcessing` /
//!   `CanIncludeInClipboardHistory`).
//! - File reference reading via `CF_HDROP` (`DragQueryFileW`) with retry backoff on `OpenClipboard`.
//! - Foreground window capture, source process name resolution, focus restoration, and `SendInput` `Ctrl+V`.

use crate::contracts::dto::{CapabilityInfoDto, CapabilityStatus, PlatformCapabilitiesDto};
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::error::{CoreError, CoreResult};
use crate::platform::PlatformBundle;
use crate::ports::platform::{
    ClipboardWatcher, FocusAdapter, FocusTarget, PasteInputAdapter, PlatformCapabilitiesProvider,
};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
    RemoveClipboardFormatListener,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow,
    GetMessageW, GetWindowThreadProcessId, IsWindow, RegisterClassW, SetForegroundWindow,
    TranslateMessage, HWND_MESSAGE, MSG, WM_CLIPBOARDUPDATE, WNDCLASSW,
};

/// Thread-safe versioned condition variable bridging the Win32 window proc and capture worker.
struct WatcherSignal {
    /// Monotonically incremented on every `WM_CLIPBOARDUPDATE` message.
    version: Mutex<u64>,
    /// Condition variable woken whenever `version` advances.
    cvar: Condvar,
}

impl WatcherSignal {
    /// Creates a new [`WatcherSignal`] initialized at version `0`.
    fn new() -> Self {
        Self {
            version: Mutex::new(0),
            cvar: Condvar::new(),
        }
    }

    /// Advances the version counter and wakes all threads waiting on clipboard updates.
    fn notify(&self) {
        if let Ok(mut guard) = self.version.lock() {
            *guard = guard.wrapping_add(1);
            self.cvar.notify_all();
        }
    }

    /// Waits up to `timeout` for the signal version to differ from `last_seen`.
    ///
    /// Outputs: `Some(new_version)` if an update occurred, or `None` on timeout/lock failure.
    fn wait_for_next(&self, last_seen: u64, timeout: Duration) -> Option<u64> {
        let guard = self.version.lock().ok()?;
        if *guard != last_seen {
            return Some(*guard);
        }
        let (next, _timeout_res) = self.cvar.wait_timeout(guard, timeout).ok()?;
        if *next != last_seen {
            Some(*next)
        } else {
            None
        }
    }
}

/// Process-wide signal shared with the `extern "system"` Win32 window procedure.
static CLIPBOARD_SIGNAL: OnceLock<Arc<WatcherSignal>> = OnceLock::new();

/// Returns (lazily initializing on first call) the global [`WatcherSignal`] handle.
fn global_signal() -> Arc<WatcherSignal> {
    CLIPBOARD_SIGNAL
        .get_or_init(|| Arc::new(WatcherSignal::new()))
        .clone()
}

/// Win32 window procedure for ClipVault's hidden message-only clipboard listener window.
///
/// Wakes the capture worker on `WM_CLIPBOARDUPDATE` and delegates all other messages
/// to `DefWindowProcW`.
unsafe extern "system" fn clipboard_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CLIPBOARDUPDATE {
        if let Some(sig) = CLIPBOARD_SIGNAL.get() {
            sig.notify();
        }
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Native Windows [`ClipboardWatcher`] backed by `AddClipboardFormatListener`.
struct WindowsClipboardWatcher {
    /// Shared notification signal triggered by `clipboard_wnd_proc`.
    signal: Arc<WatcherSignal>,
    /// Last signal version already consumed by the capture worker.
    last_version: Mutex<u64>,
    /// Set to `true` once the message-only window is successfully registered.
    native_listener_active: Arc<std::sync::atomic::AtomicBool>,
}

impl WindowsClipboardWatcher {
    /// Spawns a dedicated background thread running a Win32 message loop on a hidden
    /// `HWND_MESSAGE` window subscribed to clipboard format updates.
    ///
    /// Shutdown note: this listener thread terminates automatically when the process
    /// exits (or if `GetMessageW` returns `<= 0`), removing the listener and destroying
    /// the hidden window on its way out.
    fn new() -> Self {
        let signal = global_signal();
        let active = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let active_flag = active.clone();

        let _ = thread::Builder::new()
            .name("clipvault-win-clipboard-listener".to_string())
            .spawn(move || unsafe {
                let class_name: Vec<u16> = "ClipVaultClipboardListener\0".encode_utf16().collect();
                let hinstance = GetModuleHandleW(std::ptr::null());

                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(clipboard_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    return;
                }

                if AddClipboardFormatListener(hwnd) == 0 {
                    DestroyWindow(hwnd);
                    return;
                }

                active_flag.store(true, std::sync::atomic::Ordering::Release);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, hwnd, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                RemoveClipboardFormatListener(hwnd);
                DestroyWindow(hwnd);
            });

        Self {
            signal,
            last_version: Mutex::new(0),
            native_listener_active: active,
        }
    }
}

impl ClipboardWatcher for WindowsClipboardWatcher {
    /// Waits for a `WM_CLIPBOARDUPDATE` signal up to `timeout_ms`.
    ///
    /// Falls back to a short sleep (max 350 ms) if the native message-only window
    /// has not finished initializing yet.
    fn wait_for_change(&self, timeout_ms: u64) -> bool {
        if !self
            .native_listener_active
            .load(std::sync::atomic::Ordering::Acquire)
        {
            // Fallback polling if message-only window hasn't initialized yet
            thread::sleep(Duration::from_millis(timeout_ms.min(350)));
            return true;
        }
        let last = self.last_version.lock().map(|g| *g).unwrap_or(0);
        if let Some(next) = self
            .signal
            .wait_for_next(last, Duration::from_millis(timeout_ms))
        {
            if let Ok(mut g) = self.last_version.lock() {
                *g = next;
            }
            return true;
        }
        false
    }

    /// Returns the Win32 clipboard sequence number via `GetClipboardSequenceNumber`.
    fn sequence_number(&self) -> Option<u32> {
        Some(unsafe { GetClipboardSequenceNumber() })
    }

    /// Checks Windows privacy clipboard formats (`ExcludeClipboardContentFromMonitorProcessing`
    /// and `CanIncludeInClipboardHistory`) used by password managers and sensitive apps.
    fn is_confidential(&self) -> bool {
        unsafe {
            let exclude_name: Vec<u16> =
                "ExcludeClipboardContentFromMonitorProcessing\0"
                    .encode_utf16()
                    .collect();
            let exclude_fmt = RegisterClipboardFormatW(exclude_name.as_ptr());
            if exclude_fmt != 0 && IsClipboardFormatAvailable(exclude_fmt) != 0 {
                return true;
            }

            let history_name: Vec<u16> = "CanIncludeInClipboardHistory\0".encode_utf16().collect();
            let history_fmt = RegisterClipboardFormatW(history_name.as_ptr());
            if history_fmt != 0 && IsClipboardFormatAvailable(history_fmt) != 0 {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    let mut excluded = false;
                    let handle = GetClipboardData(history_fmt);
                    if !handle.is_null() {
                        let ptr = GlobalLock(handle) as *const u32;
                        if !ptr.is_null() {
                            excluded = *ptr == 0;
                            GlobalUnlock(handle);
                        }
                    }
                    CloseClipboard();
                    if excluded {
                        return true;
                    }
                }
            }
            false
        }
    }

    /// Reads copied file paths from the Windows `CF_HDROP` clipboard format.
    ///
    /// Retries `OpenClipboard` up to 5 times with a 15 ms backoff because another
    /// app may briefly hold the global clipboard lock right after a copy completes.
    /// Caps the extracted path count at 256 to avoid excessive memory usage.
    fn read_file_references(&self) -> Option<Vec<String>> {
        // CF_HDROP (15) holds a shell HDROP handle listing copied file/folder paths.
        const CF_HDROP: u32 = 15;
        unsafe {
            if IsClipboardFormatAvailable(CF_HDROP) == 0 {
                return None;
            }
            // Retry OpenClipboard with short backoff in case the source app still owns the lock.
            let mut opened = false;
            for _ in 0..5 {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    opened = true;
                    break;
                }
                thread::sleep(Duration::from_millis(15));
            }
            if !opened {
                return None;
            }
            let handle = GetClipboardData(CF_HDROP);
            if handle.is_null() {
                CloseClipboard();
                return None;
            }
            let hdrop = handle as HDROP;
            let count = DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0);
            if count == 0 || count > 256 {
                CloseClipboard();
                return None;
            }
            let mut paths = Vec::with_capacity(count as usize);
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0);
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; len as usize + 1];
                let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), buf.len() as u32);
                if copied > 0 {
                    paths.push(OsString::from_wide(&buf[..copied as usize]).to_string_lossy().to_string());
                }
            }
            CloseClipboard();
            if paths.is_empty() {
                None
            } else {
                Some(paths)
            }
        }
    }
}

/// Win32 implementation of [`FocusAdapter`] using `GetForegroundWindow` and `SetForegroundWindow`.
struct WindowsFocusAdapter;
/// Win32 implementation of [`PasteInputAdapter`] synthesizing `Ctrl+V` via `SendInput`.
struct WindowsInputAdapter;
/// Win32 [`PlatformCapabilitiesProvider`] reporting native Windows support status.
struct WindowsCapabilities;

impl FocusAdapter for WindowsFocusAdapter {
    /// Captures the currently focused Win32 `HWND` as an opaque [`FocusTarget`].
    fn capture_foreground_target(&self) -> Option<FocusTarget> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            None
        } else {
            Some(FocusTarget {
                handle: hwnd as usize,
            })
        }
    }

    /// Resolves the foreground window's executable name via `QueryFullProcessImageNameW`.
    ///
    /// Returns `None` if no window is focused or if Windows denies limited process query access
    /// (for example, certain elevated or protected processes).
    fn get_foreground_source_app(&self) -> Option<SourceAppInfo> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid == 0 {
            return None;
        }
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if process.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) };
        unsafe {
            CloseHandle(process);
        }
        if ok == 0 || len == 0 {
            return None;
        }
        let full_path = OsString::from_wide(&buf[..len as usize]);
        let path = Path::new(&full_path);
        let file_name = path.file_name()?.to_string_lossy().to_string();
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| file_name.clone());
        Some(SourceAppInfo {
            platform: "windows".to_string(),
            app_key: file_name.to_lowercase(),
            display_name: prettify_app_name(&stem),
        })
    }

    /// Restores focus to a saved `HWND` after verifying it is still a live window with `IsWindow`.
    fn restore_target(&self, target: &FocusTarget) -> CoreResult<bool> {
        let hwnd = target.handle as HWND;
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            return Ok(false);
        }
        let ok = unsafe { SetForegroundWindow(hwnd) };
        Ok(ok != 0)
    }
}

impl PasteInputAdapter for WindowsInputAdapter {
    /// Synthesizes a `Ctrl+V` key-down/key-up sequence using Win32 `SendInput`.
    ///
    /// Returns [`CoreError::PermissionRequired`] if fewer events than expected were injected
    /// (commonly caused by UIPI when targeting an elevated window).
    fn send_paste_shortcut(&self) -> CoreResult<()> {
        let inputs = [
            make_key_input(VK_CONTROL, 0),
            make_key_input(VK_V, 0),
            make_key_input(VK_V, KEYEVENTF_KEYUP),
            make_key_input(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
        if sent != inputs.len() as u32 {
            return Err(CoreError::PermissionRequired(
                "Could not dispatch paste shortcut to the target window.".to_string(),
            ));
        }
        Ok(())
    }
}

impl PlatformCapabilitiesProvider for WindowsCapabilities {
    /// Reports native Win32 support status for capture, source app, shortcuts, focus, and auto-paste.
    fn capabilities(&self) -> PlatformCapabilitiesDto {
        PlatformCapabilitiesDto {
            os: "windows".to_string(),
            session: "win32".to_string(),
            capture: CapabilityInfoDto {
                status: CapabilityStatus::Supported,
                note: "Event-driven native WM_CLIPBOARDUPDATE listener with sequence checks (text + PNG images)."
                    .to_string(),
            },
            source_app: CapabilityInfoDto {
                status: CapabilityStatus::Supported,
                note: "Best-effort foreground process identification; unknown when inaccessible."
                    .to_string(),
            },
            global_shortcuts: CapabilityInfoDto {
                status: CapabilityStatus::Supported,
                note: "Global hotkeys registered with conflict detection.".to_string(),
            },
            focus_recovery: CapabilityInfoDto {
                status: CapabilityStatus::Supported,
                note: "Restores verified previous window before paste dispatch.".to_string(),
            },
            auto_paste: CapabilityInfoDto {
                status: CapabilityStatus::Supported,
                note: "Elevated or protected windows may refuse synthetic input; manual fallback stays available."
                    .to_string(),
            },
        }
    }
}

/// Helper that constructs a single Win32 keyboard [`INPUT`] event.
///
/// Inputs:
/// - `vk`: virtual-key code (e.g. `VK_CONTROL`, `VK_V`).
/// - `flags`: event flags (`0` for key-down, `KEYEVENTF_KEYUP` for key-up).
fn make_key_input(vk: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Maps common Windows executable stems to friendlier product names for display.
fn prettify_app_name(stem: &str) -> String {
    match stem.to_lowercase().as_str() {
        "code" => "Visual Studio Code".to_string(),
        "msedge" => "Microsoft Edge".to_string(),
        "chrome" => "Google Chrome".to_string(),
        "firefox" => "Firefox".to_string(),
        "windowsterminal" | "wt" => "Windows Terminal".to_string(),
        "powershell" | "pwsh" => "PowerShell".to_string(),
        "notepad" => "Notepad".to_string(),
        "explorer" => "File Explorer".to_string(),
        "onenote" => "OneNote".to_string(),
        _ => stem.to_string(),
    }
}

/// Constructs a [`PlatformBundle`] wired to the native Win32 adapters and watcher thread.
pub fn create_windows_platform() -> PlatformBundle {
    PlatformBundle {
        focus: Arc::new(WindowsFocusAdapter),
        input: Arc::new(WindowsInputAdapter),
        capabilities: Arc::new(WindowsCapabilities),
        watcher: Arc::new(WindowsClipboardWatcher::new()),
    }
}
