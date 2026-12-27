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

pub struct AppState {
    pub store: Arc<Store>,
    pub platform: PlatformBundle,
    pub clock: Arc<dyn Clock>,
    pub paused: AtomicBool,
    pub private_mode: AtomicBool,
    pub shutdown: AtomicBool,
    pub skipped_count: AtomicU64,
    pub storage_error: Mutex<Option<String>>,
    pub suppressed_hash: Mutex<Option<String>>,
    pub saved_focus_target: Mutex<Option<FocusTarget>>,
    pub shortcut_statuses: Mutex<Vec<ShortcutStatusDto>>,
    pub vault_state: Mutex<VaultStateKind>,
    pub vault_mode: Mutex<Option<String>>,
    pub vault_generation: AtomicU64,
    pub vault_keys: Mutex<Option<VaultKeys>>,
    pub vault_error: Mutex<Option<String>>,
}

impl AppState {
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

    pub fn vault_status(&self) -> VaultStatusDto {
        VaultStatusDto {
            state: *self.vault_state.lock(),
            mode: self.vault_mode.lock().clone(),
            generation: self.vault_generation.load(Ordering::Acquire),
            sqlcipher_active: true,
            error: self.vault_error.lock().clone(),
        }
    }

    pub fn lock_vault(&self) -> VaultStatusDto {
        *self.vault_state.lock() = VaultStateKind::Locking;
        self.store.clear_encryption_context();
        *self.vault_keys.lock() = None; // Zeroizes on drop
        self.vault_generation.fetch_add(1, Ordering::AcqRel);
        *self.vault_state.lock() = VaultStateKind::Locked;
        self.vault_status()
    }

    pub fn unlock_vault(&self, vault_id: String, keys: Arc<VaultKeys>) -> VaultStatusDto {
        *self.vault_state.lock() = VaultStateKind::Unlocking;
        self.store.set_encryption_context(vault_id, keys.clone());
        *self.vault_keys.lock() = None;
        self.vault_generation.fetch_add(1, Ordering::AcqRel);
        *self.vault_state.lock() = VaultStateKind::Unlocked;
        *self.vault_error.lock() = None;
        self.vault_status()
    }

    pub fn is_vault_unlocked(&self) -> bool {
        *self.vault_state.lock() == VaultStateKind::Unlocked
    }

    pub fn increment_skipped(&self) {
        self.skipped_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn set_storage_error(&self, err: Option<String>) {
        *self.storage_error.lock() = err;
    }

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
