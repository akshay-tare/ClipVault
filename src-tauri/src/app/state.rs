//! Thread-safe shared application state for ClipVault.
//!
//! [`AppState`] is wrapped in an `Arc` and injected into Tauri's managed state,
//! system tray handlers, global shortcut callbacks, and the clipboard capture
//! worker thread. Using atomics and `parking_lot::Mutex` lets these threads
//! coordinate pause/private/shutdown flags and vault lock status safely without
//! blocking the UI thread unnecessarily.

use crate::contracts::dto::{
    MonitoringStateKind, MonitoringStatusDto, ShortcutStatusDto, VaultStateKind, VaultStatusDto,
};
use crate::platform::PlatformBundle;
use crate::ports::platform::FocusTarget;
use crate::storage::encryption::keys::VaultKeys;
use crate::storage::repository::Store;
use crate::support::clock::Clock;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Central runtime state shared by all ClipVault threads and Tauri commands.
///
/// Most fields use interior mutability (`AtomicBool`, `AtomicU64`, or `Mutex`)
/// so the state can be read and updated concurrently through an `Arc<AppState>`.
pub struct AppState {
    /// Handle to the SQLCipher-backed database repository and file paths.
    pub store: Arc<Store>,
    /// OS-specific adapters for focus tracking, paste input, capabilities, and clipboard watching.
    pub platform: PlatformBundle,
    /// Injectable clock used for timestamps and periodic retention cleanup.
    pub clock: Arc<dyn Clock>,
    /// When `true`, the capture worker skips saving new clipboard items until resumed.
    pub paused: AtomicBool,
    /// When `true`, monitoring runs in private mode and new copies are never persisted.
    pub private_mode: AtomicBool,
    /// Cooperative shutdown flag set on app exit so background loops exit cleanly.
    pub shutdown: AtomicBool,
    /// Running count of clipboard items skipped by privacy rules, size limits, or automation rules.
    pub skipped_count: AtomicU64,
    /// Most recent storage or clipboard availability error, if any.
    pub storage_error: Mutex<Option<String>>,
    /// Payload hash temporarily suppressed (e.g., when ClipVault itself writes to the clipboard).
    pub suppressed_hash: Mutex<Option<String>>,
    /// Window focus target saved right before opening Quick Paste so paste can return focus.
    pub saved_focus_target: Mutex<Option<FocusTarget>>,
    /// Registration status for each configured global keyboard shortcut.
    pub shortcut_statuses: Mutex<Vec<ShortcutStatusDto>>,
    /// Current lifecycle state of the encrypted vault (e.g., `Unlocked`, `Locked`).
    pub vault_state: Mutex<VaultStateKind>,
    /// Active key-protection mode name (for example, `"os_protected"` for Windows DPAPI).
    pub vault_mode: Mutex<Option<String>>,
    /// Monotonically increasing counter bumped on every vault lock/unlock transition.
    pub vault_generation: AtomicU64,
    /// Optional in-memory vault keys slot; cleared on lock so key material zeroizes on drop.
    pub vault_keys: Mutex<Option<VaultKeys>>,
    /// Most recent vault-related error message, if any.
    pub vault_error: Mutex<Option<String>>,
}

impl AppState {
    /// Constructs a new [`AppState`] with monitoring active and the vault initially unlocked.
    ///
    /// Inputs:
    /// - `store`: initialized encrypted database repository.
    /// - `platform`: platform-native or fallback OS adapter bundle.
    /// - `clock`: clock implementation for timestamps.
    ///
    /// Outputs: a fresh `AppState` instance ready to be wrapped in `Arc`.
    pub fn new(store: Arc<Store>, platform: PlatformBundle, clock: Arc<dyn Clock>) -> Self {
        Self {
            store,
            platform,
            clock,
            paused: AtomicBool::new(false),
            private_mode: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            skipped_count: AtomicU64::new(0),
            storage_error: Mutex::new(None),
            suppressed_hash: Mutex::new(None),
            saved_focus_target: Mutex::new(None),
            shortcut_statuses: Mutex::new(Vec::new()),
            vault_state: Mutex::new(VaultStateKind::Unlocked),
            vault_mode: Mutex::new(Some("os_protected".to_string())),
            vault_generation: AtomicU64::new(1),
            vault_keys: Mutex::new(None),
            vault_error: Mutex::new(None),
        }
    }

    /// Returns a snapshot of the current vault lifecycle state for the frontend.
    ///
    /// Outputs: a [`VaultStatusDto`] describing state, protection mode, generation, and error.
    pub fn vault_status(&self) -> VaultStatusDto {
        VaultStatusDto {
            state: *self.vault_state.lock(),
            mode: self.vault_mode.lock().clone(),
            generation: self.vault_generation.load(Ordering::Acquire),
            sqlcipher_active: true,
            error: self.vault_error.lock().clone(),
        }
    }

    /// Locks the vault and clears in-memory encryption context and key material.
    ///
    /// Side effects: transitions `vault_state` through `Locking` to `Locked`, clears
    /// the repository's encryption context, drops `vault_keys` (zeroizing sensitive
    /// bytes), and increments `vault_generation`.
    ///
    /// Outputs: the updated [`VaultStatusDto`].
    pub fn lock_vault(&self) -> VaultStatusDto {
        *self.vault_state.lock() = VaultStateKind::Locking;
        self.store.clear_encryption_context();
        *self.vault_keys.lock() = None; // Zeroizes on drop
        self.vault_generation.fetch_add(1, Ordering::AcqRel);
        *self.vault_state.lock() = VaultStateKind::Locked;
        self.vault_status()
    }

    /// Unlocks the vault by installing the provided decryption keys into the store.
    ///
    /// Inputs:
    /// - `vault_id`: identifier of the unlocked vault manifest.
    /// - `keys`: derived/unwrapped vault keys shared with the repository.
    ///
    /// Side effects: transitions `vault_state` through `Unlocking` to `Unlocked`,
    /// updates `store`'s encryption context, increments `vault_generation`, and clears
    /// any previous `vault_error`.
    ///
    /// Outputs: the updated [`VaultStatusDto`].
    pub fn unlock_vault(&self, vault_id: String, keys: Arc<VaultKeys>) -> VaultStatusDto {
        *self.vault_state.lock() = VaultStateKind::Unlocking;
        self.store.set_encryption_context(vault_id, keys.clone());
        *self.vault_keys.lock() = None;
        self.vault_generation.fetch_add(1, Ordering::AcqRel);
        *self.vault_state.lock() = VaultStateKind::Unlocked;
        *self.vault_error.lock() = None;
        self.vault_status()
    }

    /// Returns `true` when the vault is currently in the [`VaultStateKind::Unlocked`] state.
    pub fn is_vault_unlocked(&self) -> bool {
        *self.vault_state.lock() == VaultStateKind::Unlocked
    }

    /// Atomically increments the counter of skipped clipboard captures.
    ///
    /// Side effects: updates `skipped_count` using relaxed atomic ordering.
    pub fn increment_skipped(&self) {
        self.skipped_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Records or clears the latest storage/clipboard error message.
    ///
    /// Inputs: `err` is `Some(message)` to report an error, or `None` to clear it.
    pub fn set_storage_error(&self, err: Option<String>) {
        *self.storage_error.lock() = err;
    }

    /// Builds a snapshot of clipboard monitoring status for UI display.
    ///
    /// State precedence (highest to lowest): `Stopping` -> `StorageError` -> `Idle`
    /// (consent not granted) -> `Private` -> `Paused` -> `Active`.
    ///
    /// Outputs: a [`MonitoringStatusDto`] including flags, skip count, reason, and store revision.
    pub fn monitoring_status(&self) -> MonitoringStatusDto {
        let consent_granted = self
            .store
            .get_settings()
            .map(|s| s.consent_granted)
            .unwrap_or(false);
        let paused = self.paused.load(Ordering::Relaxed);
        let private_mode = self.private_mode.load(Ordering::Relaxed);
        let storage_err = self.storage_error.lock().clone();

        let (state, reason) = if self.shutdown.load(Ordering::Relaxed) {
            (MonitoringStateKind::Stopping, Some("Shutting down".to_string()))
        } else if let Some(msg) = storage_err {
            (MonitoringStateKind::StorageError, Some(msg))
        } else if !consent_granted {
            (
                MonitoringStateKind::Idle,
                Some("Enable clipboard monitoring to start capturing history.".to_string()),
            )
        } else if private_mode {
            (
                MonitoringStateKind::Private,
                Some("Private mode active — new copies are not saved.".to_string()),
            )
        } else if paused {
            (
                MonitoringStateKind::Paused,
                Some("Monitoring paused by user.".to_string()),
            )
        } else {
            (MonitoringStateKind::Active, None)
        };

        MonitoringStatusDto {
            state,
            consent_granted,
            paused,
            private_mode,
            skipped_count: self.skipped_count.load(Ordering::Relaxed),
            reason,
            revision: self.store.current_revision(),
        }
    }
}
