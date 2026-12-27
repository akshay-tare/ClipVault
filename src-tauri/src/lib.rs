pub mod app;
pub mod commands;
pub mod contracts;
pub mod core;
pub mod platform;
pub mod ports;
pub mod storage;
pub mod support;
pub mod workers;

use crate::app::state::AppState;
use crate::contracts::dto::ShortcutStatusDto;
use crate::contracts::events::{RevisionEvent, EVENT_MONITORING_CHANGED};
use crate::storage::database::open_encrypted_database;
use crate::storage::paths::AppPaths;
use crate::storage::repository::Store;
use crate::support::clock::SystemClock;
use crate::workers::capture_worker::spawn_capture_worker;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

fn toggle_quick_paste(app: &AppHandle, state: &Arc<AppState>) {
    if let Some(qp) = app.get_webview_window("quick-paste") {
        let is_visible = qp.is_visible().unwrap_or(false);
        if is_visible {
            let _ = qp.hide();
        } else {
            let target = state.platform.focus.capture_foreground_target();
            *state.saved_focus_target.lock() = target;
            let _ = qp.show();
            let _ = qp.set_focus();
        }
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn setup_tray(app: &AppHandle, state: Arc<AppState>) -> tauri::Result<()> {
    let open_history = MenuItem::with_id(app, "open_history", "Open ClipVault", true, None::<&str>)?;
    let open_qp = MenuItem::with_id(app, "open_qp", "Open Quick Paste (Ctrl+Shift+Space)", true, None::<&str>)?;
    let toggle_pause =
        MenuItem::with_id(app, "toggle_pause", "Pause / Resume Monitoring", true, None::<&str>)?;
    let toggle_private =
        MenuItem::with_id(app, "toggle_private", "Toggle Private Mode", true, None::<&str>)?;
    let lock_vault = MenuItem::with_id(app, "lock_vault", "Lock Vault", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit ClipVault", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&open_history, &open_qp, &toggle_pause, &toggle_private, &lock_vault, &quit],
    )?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("ClipVault — Local Clipboard Manager")
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open_qp" => toggle_quick_paste(app, &state),
            "open_history" => show_main_window(app),
            "toggle_pause" => {
                let next = !state.paused.load(Ordering::Relaxed);
                state.paused.store(next, Ordering::Relaxed);
                let _ = app.emit(
                    EVENT_MONITORING_CHANGED,
                    RevisionEvent {
                        revision: state.store.current_revision(),
                        reason: "tray_pause_toggle".to_string(),
                    },
                );
            }
            "toggle_private" => {
                let next = !state.private_mode.load(Ordering::Relaxed);
                state.private_mode.store(next, Ordering::Relaxed);
                let _ = app.emit(
                    EVENT_MONITORING_CHANGED,
                    RevisionEvent {
                        revision: state.store.current_revision(),
                        reason: "tray_private_toggle".to_string(),
                    },
                );
            }
            "lock_vault" => {
                let _ = state.lock_vault();
                let _ = app.emit(
                    EVENT_MONITORING_CHANGED,
                    RevisionEvent {
                        revision: state.store.current_revision(),
                        reason: "tray_vault_locked".to_string(),
                    },
                );
            }
            "quit" => {
                state.shutdown.store(true, Ordering::Relaxed);
                app.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let _ = builder.build(app)?;
    Ok(())
}

pub fn register_shortcuts(app: &AppHandle, state: Arc<AppState>) {
    let _ = app.global_shortcut().unregister_all();
    let settings = state.store.get_settings().unwrap_or_default();
    let entries = [
        ("quick_paste", settings.shortcut_quick_paste),
        ("history", settings.shortcut_history),
        ("toggle_monitoring", settings.shortcut_toggle_monitoring),
    ];

    let mut statuses = Vec::new();
    for (action, binding) in entries {
        let parsed = binding.parse::<Shortcut>();
        match parsed {
            Ok(shortcut) => {
                let action_name = action.to_string();
                let st = state.clone();
                let res = app.global_shortcut().on_shortcut(shortcut, move |app, _sc, ev| {
                    if ev.state() != ShortcutState::Pressed {
                        return;
                    }
                    match action_name.as_str() {
                        "quick_paste" => toggle_quick_paste(app, &st),
                        "history" => show_main_window(app),
                        "toggle_monitoring" => {
                            let next = !st.paused.load(Ordering::Relaxed);
                            st.paused.store(next, Ordering::Relaxed);
                            let _ = app.emit(
                                EVENT_MONITORING_CHANGED,
                                RevisionEvent {
                                    revision: st.store.current_revision(),
                                    reason: "shortcut_toggle".to_string(),
                                },
                            );
                        }
                        _ => {}
                    }
                });
                match res {
                    Ok(()) => statuses.push(ShortcutStatusDto {
                        action: action.to_string(),
                        binding,
                        registered: true,
                        error: None,
                    }),
                    Err(err) => statuses.push(ShortcutStatusDto {
                        action: action.to_string(),
                        binding,
                        registered: false,
                        error: Some(err.to_string()),
                    }),
                }
            }
            Err(err) => statuses.push(ShortcutStatusDto {
                action: action.to_string(),
                binding,
                registered: false,
                error: Some(err.to_string()),
            }),
        }
    }
    *state.shortcut_statuses.lock() = statuses;
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let clock = Arc::new(SystemClock);
    let paths = AppPaths::resolve_default().expect("failed to resolve ClipVault data directory");
    let manifest_path = paths.root_dir.join("vault.bootstrap.json");

    // Provision or unlock OS-protected (Windows DPAPI) vault key BEFORE opening SQLCipher database.
    // Fail closed if key provisioning or unwrapping fails — never fall back to plaintext SQLite.
    let (vault_id, keys) = match crate::storage::encryption::bootstrap::VaultBootstrap::load(&manifest_path)
        .expect("failed to read vault bootstrap manifest")
    {
        Some(manifest) => {
            let k = manifest
                .unlock(None)
                .expect("failed to unlock OS-protected vault key (Windows DPAPI)");
            (manifest.vault_id, Arc::new(k))
        }
        None => {
            let vid = crate::support::ids::new_public_id();
            let k = crate::storage::encryption::keys::VaultKeys::generate(&vid)
                .expect("failed to generate vault root key from OS CSPRNG");
            let manifest =
                crate::storage::encryption::bootstrap::VaultBootstrap::provision_os_protected(
                    vid.clone(),
                    &k,
                )
                .expect("failed to protect vault root key with Windows DPAPI");
            manifest
                .save_atomic(&manifest_path)
                .expect("failed to persist vault bootstrap manifest");
            (vid, Arc::new(k))
        }
    };

    let conn = open_encrypted_database(&paths.database_file, keys.db_key_bytes(), clock.as_ref())
        .expect("failed to open SQLCipher-encrypted ClipVault database");
    let store = Arc::new(Store::new(conn, paths));
    store.set_encryption_context(vault_id, keys);

    let platform = platform::create_platform();
    let state = Arc::new(AppState::new(store, platform, clock));

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();
            let _ = setup_tray(&handle, state.clone());
            register_shortcuts(&handle, state.clone());
            spawn_capture_worker(handle, state.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let label = window.label();
                if label == "quick-paste" {
                    api.prevent_close();
                    let _ = window.hide();
                } else if label == "main" {
                    let close_to_tray = window
                        .state::<Arc<AppState>>()
                        .store
                        .get_settings()
                        .map(|s| s.close_to_tray)
                        .unwrap_or(true);
                    if close_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::history_list,
            commands::history_get,
            commands::history_pin,
            commands::history_favorite,
            commands::history_delete,
            commands::history_clear_unpinned,
            commands::search_items,
            commands::search_validate_regex,
            commands::copy_item,
            commands::paste_item,
            commands::monitoring_status,
            commands::monitoring_set_paused,
            commands::monitoring_set_private_mode,
            commands::settings_get,
            commands::settings_update,
            commands::shortcuts_status,
            commands::privacy_exclusions_list,
            commands::privacy_exclusions_add,
            commands::privacy_exclusions_remove,
            commands::trash_list,
            commands::trash_restore,
            commands::trash_delete_permanently,
            commands::trash_empty,
            commands::storage_usage,
            commands::get_usage_stats,
            commands::rules_list,
            commands::rules_upsert,
            commands::rules_toggle,
            commands::rules_delete,
            commands::backup_export,
            commands::backup_inspect,
            commands::backup_restore,
            commands::export_csv,
            commands::data_full_reset,
            commands::platform_capabilities,
            commands::window_hide_quick_paste,
            commands::window_open_main,
            commands::collections_list,
            commands::collections_create,
            commands::collections_delete,
            commands::snippets_list,
            commands::snippets_upsert,
            commands::snippets_delete,
            commands::snippet_render,
            commands::transform_text,
            commands::item_collections_get,
            commands::item_collection_set,
            commands::item_tags_get,
            commands::item_tag_add,
            commands::item_tag_remove,
            commands::vault_status,
            commands::vault_lock,
            commands::vault_unlock,
            commands::vault_change_protection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ClipVault");
}
