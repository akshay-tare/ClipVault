//! Tauri IPC command handlers for ClipVault.
//!
//! Exposes the backend API called from the frontend via `invoke(...)`. Every
//! command validates inputs, delegates persistence to `AppState.store`, converts
//! internal errors into frontend-safe `PublicError` values, and emits revision
//! events (`EVENT_HISTORY_CHANGED`, `EVENT_MONITORING_CHANGED`,
//! `EVENT_SETTINGS_CHANGED`) so open windows stay synchronized.

use crate::app::state::AppState;
use crate::contracts::dto::{
    AppSettingsDto, BackupRestoreResultDto, BackupSummaryDto, ClipboardItemDetailDto,
    HistoryFilterDto, HistoryPageDto, MonitoringStatusDto, PasteMode, PasteOutcomeKind,
    PasteResultDto, PlatformCapabilitiesDto, PrivacyExclusionDto, RegexValidationDto,
    SearchRequestDto, SearchResultDto, ShortcutStatusDto, StorageUsageDto,
};
use crate::contracts::error::PublicError;
use crate::contracts::events::{
    RevisionEvent, EVENT_HISTORY_CHANGED, EVENT_MONITORING_CHANGED, EVENT_SETTINGS_CHANGED,
};
use crate::core::clipboard::deduplication::compute_text_hash;
use crate::core::search::regex_filter::compile_safe_regex;
use crate::core::settings::models::AppSettings;
use arboard::Clipboard;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// Convenience result alias returning frontend-safe `PublicError` values.
type CmdResult<T> = Result<T, PublicError>;

/// Broadcasts a `EVENT_HISTORY_CHANGED` event with the latest store revision.
fn emit_history(app: &AppHandle, revision: u64, reason: &str) {
    let _ = app.emit(
        EVENT_HISTORY_CHANGED,
        RevisionEvent {
            revision,
            reason: reason.to_string(),
        },
    );
}

/// Broadcasts a `EVENT_MONITORING_CHANGED` event when monitoring or vault state changes.
fn emit_monitoring(app: &AppHandle, revision: u64, reason: &str) {
    let _ = app.emit(
        EVENT_MONITORING_CHANGED,
        RevisionEvent {
            revision,
            reason: reason.to_string(),
        },
    );
}

/// Broadcasts a `EVENT_SETTINGS_CHANGED` event when preferences, exclusions, or rules change.
fn emit_settings(app: &AppHandle, revision: u64, reason: &str) {
    let _ = app.emit(
        EVENT_SETTINGS_CHANGED,
        RevisionEvent {
            revision,
            reason: reason.to_string(),
        },
    );
}

/// Lists active (non-trashed) clipboard history items matching `filters`.
///
/// - **Parameters:** `filters` — pagination cursor, limit, sort order, and filter predicates.
/// - **Returns:** A `HistoryPageDto` containing summaries, optional next cursor, total count, and revision.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors mapped to `PublicError`.
#[tauri::command]
pub fn history_list(
    state: State<'_, Arc<AppState>>,
    filters: HistoryFilterDto,
) -> CmdResult<HistoryPageDto> {
    state
        .store
        .list_history(&filters, false)
        .map_err(Into::into)
}

/// Fetches full detail for a single clipboard item by its public ID.
///
/// - **Parameters:** `item_id` — public identifier of the clipboard item.
/// - **Returns:** `ClipboardItemDetailDto` including text content, file paths, or base64 image preview.
/// - **Events emitted:** None.
/// - **Errors:** `ItemNotFound` if absent, `PermissionRequired` if an encrypted attachment is locked, or storage errors.
#[tauri::command]
pub fn history_get(
    state: State<'_, Arc<AppState>>,
    item_id: String,
) -> CmdResult<ClipboardItemDetailDto> {
    state.store.get_item_detail(&item_id).map_err(Into::into)
}

/// Pins or unpins an active clipboard item so it is protected from retention cleanup.
///
/// - **Parameters:** `item_id` — public item ID; `desired` — target pinned state.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "pin"`).
/// - **Errors:** `ItemNotFound` if the item does not exist or is trashed.
#[tauri::command]
pub fn history_pin(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    desired: bool,
) -> CmdResult<u64> {
    let rev = state.store.set_pinned(&item_id, desired)?;
    emit_history(&app, rev, "pin");
    Ok(rev)
}

/// Marks or unmarks an active clipboard item as a favorite.
///
/// - **Parameters:** `item_id` — public item ID; `desired` — target favorite state.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "favorite"`).
/// - **Errors:** `ItemNotFound` if the item does not exist or is trashed.
#[tauri::command]
pub fn history_favorite(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    desired: bool,
) -> CmdResult<u64> {
    let rev = state.store.set_favorite(&item_id, desired)?;
    emit_history(&app, rev, "favorite");
    Ok(rev)
}

/// Soft-deletes one or more active clipboard items by moving them to Trash.
///
/// - **Parameters:** `item_ids` — public IDs to move to Trash.
/// - **Returns:** Latest store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "delete"`) if at least one item moved.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn history_delete(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_ids: Vec<String>,
) -> CmdResult<u64> {
    let (affected, rev) = state
        .store
        .move_to_trash(&item_ids, state.clock.now_millis())?;
    if affected > 0 {
        emit_history(&app, rev, "delete");
    }
    Ok(rev)
}

/// Moves all unpinned active clipboard items to Trash.
///
/// - **Parameters:** None.
/// - **Returns:** Latest store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "clear_unpinned"`) if any item moved.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn history_clear_unpinned(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> CmdResult<u64> {
    let (affected, rev) = state
        .store
        .clear_unpinned_history(state.clock.now_millis())?;
    if affected > 0 {
        emit_history(&app, rev, "clear_unpinned");
    }
    Ok(rev)
}

/// Searches active clipboard history using literal (FTS5/LIKE/GLOB) or regex mode.
///
/// - **Parameters:** `request` — query text, search mode, case sensitivity, and filters.
/// - **Returns:** `SearchResultDto` with matching page, request ID echo, elapsed time, and truncation flag.
/// - **Events emitted:** None.
/// - **Errors:** Invalid/unsafe regex or database errors.
#[tauri::command]
pub fn search_items(
    state: State<'_, Arc<AppState>>,
    request: SearchRequestDto,
) -> CmdResult<SearchResultDto> {
    state.store.search_items(&request).map_err(Into::into)
}

/// Validates a user-supplied regex pattern before executing a search or saving a rule.
///
/// Empty/whitespace patterns are treated as valid. Returns `RegexValidationDto`
/// with `valid = false` and an explanatory message when compilation fails.
#[tauri::command]
pub fn search_validate_regex(pattern: String, case_sensitive: bool) -> RegexValidationDto {
    if pattern.trim().is_empty() {
        return RegexValidationDto {
            valid: true,
            error: None,
        };
    }
    match compile_safe_regex(&pattern, case_sensitive) {
        Ok(_) => RegexValidationDto {
            valid: true,
            error: None,
        },
        Err(err) => RegexValidationDto {
            valid: false,
            error: Some(err.to_string()),
        },
    }
}

/// Copies a stored clipboard item (image or text) back to the OS clipboard.
///
/// Records the payload hash in `state.suppressed_hash` so the clipboard watcher
/// does not re-capture ClipVault's own write as a new duplicate item.
///
/// - **Parameters:** `item_id` — public ID of the item to copy; `_mode` — paste mode placeholder.
/// - **Returns:** `PasteResultDto` describing the copy outcome and new revision.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "copied"`).
/// - **Errors:** `ItemNotFound`, `ClipboardUnavailable`, or storage errors.
#[tauri::command]
pub fn copy_item(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    _mode: PasteMode,
) -> CmdResult<PasteResultDto> {
    let detail = state.store.get_item_detail(&item_id)?;
    let mut cb = Clipboard::new().map_err(|e| {
        PublicError::new(
            crate::contracts::error::ErrorCode::ClipboardUnavailable,
            format!("Clipboard unavailable: {e}"),
            true,
        )
    })?;

    if detail.summary.format_kind == crate::contracts::dto::FormatKind::Image {
        if let Some(ref data_url) = detail.image_data_url {
            if let Some(b64) = data_url.split(',').nth(1) {
                use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
                if let Ok(png_bytes) = BASE64.decode(b64) {
                    if let Ok(img) = image::load_from_memory(&png_bytes) {
                        let rgba = img.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        let raw = rgba.into_raw();
                        let hash = crate::core::clipboard::deduplication::compute_payload_hash(
                            crate::contracts::dto::FormatKind::Image,
                            &raw,
                        );
                        *state.suppressed_hash.lock() = Some(hash);
                        cb.set_image(arboard::ImageData {
                            width: w as usize,
                            height: h as usize,
                            bytes: std::borrow::Cow::Owned(raw),
                        })
                        .map_err(|e| {
                            PublicError::new(
                                crate::contracts::error::ErrorCode::ClipboardUnavailable,
                                format!("Could not write image to clipboard: {e}"),
                                true,
                            )
                        })?;
                        let rev = state
                            .store
                            .record_item_used(&item_id, state.clock.now_millis())?;
                        emit_history(&app, rev, "copied");
                        return Ok(PasteResultDto {
                            outcome: PasteOutcomeKind::CopiedFallback,
                            message: "Image copied to clipboard.".to_string(),
                            revision: rev,
                        });
                    }
                }
            }
        }
    }

    let text = detail.text_content.unwrap_or(detail.summary.preview_text);
    let hash = compute_text_hash(detail.summary.format_kind, &text);
    *state.suppressed_hash.lock() = Some(hash);

    cb.set_text(text).map_err(|e| {
        PublicError::new(
            crate::contracts::error::ErrorCode::ClipboardUnavailable,
            format!("Could not write to clipboard: {e}"),
            true,
        )
    })?;

    let rev = state
        .store
        .record_item_used(&item_id, state.clock.now_millis())?;
    emit_history(&app, rev, "copied");

    Ok(PasteResultDto {
        outcome: PasteOutcomeKind::CopiedFallback,
        message: "Copied to clipboard.".to_string(),
        revision: rev,
    })
}

/// Copies an item to the OS clipboard, hides the Quick Paste window, restores
/// focus to the previously active app, and dispatches a paste shortcut.
///
/// Gracefully falls back to `PasteOutcomeKind::CopiedFallback` if no previous
/// window was recorded, focus restoration fails, or synthetic input is blocked.
///
/// - **Parameters:** `item_id` — public ID of the item; `mode` — requested paste mode.
/// - **Returns:** `PasteResultDto` indicating whether paste was dispatched or fell back to copy.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "copied"`) via `copy_item`.
/// - **Errors:** Propagates errors from `copy_item`.
#[tauri::command]
pub fn paste_item(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    mode: PasteMode,
) -> CmdResult<PasteResultDto> {
    let copied = copy_item(app.clone(), state.clone(), item_id, mode)?;

    // Hide Quick Paste window if open
    if let Some(qp) = app.get_webview_window("quick-paste") {
        let _ = qp.hide();
    }

    let target = state.saved_focus_target.lock().take();
    let Some(target) = target else {
        return Ok(PasteResultDto {
            outcome: PasteOutcomeKind::CopiedFallback,
            message: "Copied to clipboard. Press Ctrl+V to paste manually.".to_string(),
            revision: copied.revision,
        });
    };

    let restored = state.platform.focus.restore_target(&target).unwrap_or(false);
    if !restored {
        return Ok(PasteResultDto {
            outcome: PasteOutcomeKind::CopiedFallback,
            message: "Could not restore previous window. Item is copied — paste manually."
                .to_string(),
            revision: copied.revision,
        });
    }

    thread::sleep(Duration::from_millis(60));
    match state.platform.input.send_paste_shortcut() {
        Ok(()) => Ok(PasteResultDto {
            outcome: PasteOutcomeKind::PasteDispatched,
            message: "Paste shortcut sent to previous window.".to_string(),
            revision: copied.revision,
        }),
        Err(_) => Ok(PasteResultDto {
            outcome: PasteOutcomeKind::CopiedFallback,
            message: "Direct paste unavailable for this window. Item is copied — paste manually."
                .to_string(),
            revision: copied.revision,
        }),
    }
}

/// Returns the current clipboard monitoring state (paused, private mode, revision).
///
/// - **Parameters:** None.
/// - **Returns:** `MonitoringStatusDto`.
/// - **Events emitted:** None.
#[tauri::command]
pub fn monitoring_status(state: State<'_, Arc<AppState>>) -> MonitoringStatusDto {
    state.monitoring_status()
}

/// Pauses or resumes background clipboard capture.
///
/// - **Parameters:** `paused` — `true` to pause capture, `false` to resume.
/// - **Returns:** Updated `MonitoringStatusDto`.
/// - **Events emitted:** `EVENT_MONITORING_CHANGED` (`reason = "paused_changed"`).
#[tauri::command]
pub fn monitoring_set_paused(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    paused: bool,
) -> MonitoringStatusDto {
    state.paused.store(paused, Ordering::Relaxed);
    let status = state.monitoring_status();
    emit_monitoring(&app, status.revision, "paused_changed");
    status
}

/// Enables or disables private mode (temporarily suppresses saving new captures).
///
/// - **Parameters:** `private_mode` — `true` to enable private mode.
/// - **Returns:** Updated `MonitoringStatusDto`.
/// - **Events emitted:** `EVENT_MONITORING_CHANGED` (`reason = "private_mode_changed"`).
#[tauri::command]
pub fn monitoring_set_private_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    private_mode: bool,
) -> MonitoringStatusDto {
    state.private_mode.store(private_mode, Ordering::Relaxed);
    let status = state.monitoring_status();
    emit_monitoring(&app, status.revision, "private_mode_changed");
    status
}

/// Reads the current persisted application settings.
///
/// - **Returns:** `AppSettingsDto` including the current store revision.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn settings_get(state: State<'_, Arc<AppState>>) -> CmdResult<AppSettingsDto> {
    state
        .store
        .get_settings()
        .map(|s| s.to_dto())
        .map_err(Into::into)
}

/// Validates and saves updated application settings.
///
/// Re-registers global shortcuts if any shortcut binding changed.
///
/// - **Parameters:** `settings` — new settings payload.
/// - **Returns:** Saved `AppSettingsDto` with the bumped revision.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "updated"`) and `EVENT_MONITORING_CHANGED` (`reason = "settings_updated"`).
/// - **Errors:** Validation errors (`InvalidInput`) or storage errors.
#[tauri::command]
pub fn settings_update(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: AppSettingsDto,
) -> CmdResult<AppSettingsDto> {
    let prev = state.store.get_settings()?;
    let saved = state
        .store
        .update_settings(AppSettings::from_dto(&settings), state.clock.now_millis())?;
    if prev.shortcut_quick_paste != saved.shortcut_quick_paste
        || prev.shortcut_history != saved.shortcut_history
        || prev.shortcut_toggle_monitoring != saved.shortcut_toggle_monitoring
    {
        crate::register_shortcuts(&app, (*state).clone());
    }
    emit_settings(&app, saved.revision, "updated");
    emit_monitoring(&app, saved.revision, "settings_updated");
    Ok(saved.to_dto())
}

/// Returns the registration status of every configured global shortcut.
///
/// - **Returns:** List of `ShortcutStatusDto` entries.
/// - **Events emitted:** None.
#[tauri::command]
pub fn shortcuts_status(state: State<'_, Arc<AppState>>) -> Vec<ShortcutStatusDto> {
    state.shortcut_statuses.lock().clone()
}

/// Lists all privacy-excluded applications whose copies are ignored.
///
/// - **Returns:** `Vec<PrivacyExclusionDto>` ordered by display name.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn privacy_exclusions_list(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<Vec<PrivacyExclusionDto>> {
    state.store.list_exclusions().map_err(Into::into)
}

/// Adds or re-enables a privacy exclusion for the current OS platform.
///
/// - **Parameters:** `app_key` — platform app identifier; `display_name` — user-friendly name.
/// - **Returns:** The saved `PrivacyExclusionDto`.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "exclusion_added"`).
/// - **Errors:** `InvalidInput` if either field is empty, or storage errors.
#[tauri::command]
pub fn privacy_exclusions_add(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    app_key: String,
    display_name: String,
) -> CmdResult<PrivacyExclusionDto> {
    let platform = std::env::consts::OS;
    let (dto, rev) =
        state
            .store
            .add_exclusion(platform, &app_key, &display_name, state.clock.now_millis())?;
    emit_settings(&app, rev, "exclusion_added");
    Ok(dto)
}

/// Removes a privacy exclusion rule by its numeric row ID.
///
/// - **Parameters:** `id` — primary key of the exclusion row.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "exclusion_removed"`).
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn privacy_exclusions_remove(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: i64,
) -> CmdResult<u64> {
    let rev = state.store.remove_exclusion(id)?;
    emit_settings(&app, rev, "exclusion_removed");
    Ok(rev)
}

/// Lists soft-deleted clipboard items currently in Trash.
///
/// - **Parameters:** `filters` — pagination and filter options.
/// - **Returns:** `HistoryPageDto` of trashed items.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn trash_list(
    state: State<'_, Arc<AppState>>,
    filters: HistoryFilterDto,
) -> CmdResult<HistoryPageDto> {
    state
        .store
        .list_history(&filters, true)
        .map_err(Into::into)
}

/// Restores one or more items from Trash back into active history and re-indexes them in FTS5.
///
/// - **Parameters:** `item_ids` — public IDs to restore.
/// - **Returns:** Latest store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "trash_restore"`) if any item was restored.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn trash_restore(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_ids: Vec<String>,
) -> CmdResult<u64> {
    let (restored, rev) = state.store.restore_from_trash(&item_ids)?;
    if restored > 0 {
        emit_history(&app, rev, "trash_restore");
    }
    Ok(rev)
}

/// Permanently deletes specified items and any unreferenced attachment files on disk.
///
/// - **Parameters:** `item_ids` — public IDs to purge.
/// - **Returns:** Latest store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "trash_purge"`) if any item was deleted.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn trash_delete_permanently(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_ids: Vec<String>,
) -> CmdResult<u64> {
    let (removed, rev) = state.store.delete_permanently(&item_ids)?;
    if removed > 0 {
        emit_history(&app, rev, "trash_purge");
    }
    Ok(rev)
}

/// Permanently deletes all items currently in Trash.
///
/// - **Returns:** Latest store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "trash_empty"`) if any item was deleted.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn trash_empty(app: AppHandle, state: State<'_, Arc<AppState>>) -> CmdResult<u64> {
    let (removed, rev) = state.store.empty_trash()?;
    if removed > 0 {
        emit_history(&app, rev, "trash_empty");
    }
    Ok(rev)
}

/// Calculates disk usage and item counts against the configured storage quota.
///
/// - **Returns:** `StorageUsageDto`.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn storage_usage(state: State<'_, Arc<AppState>>) -> CmdResult<StorageUsageDto> {
    let settings = state.store.get_settings()?;
    state.store.storage_usage(&settings).map_err(Into::into)
}

/// Returns aggregate analytics for active clipboard history (counts, top apps, 14-day activity).
///
/// - **Returns:** `UsageStatsDto`.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn get_usage_stats(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<crate::contracts::dto::UsageStatsDto> {
    state
        .store
        .usage_stats(state.clock.now_millis())
        .map_err(Into::into)
}

/// Lists all automation rules ordered by priority.
///
/// - **Returns:** `Vec<AutomationRuleDto>`.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn rules_list(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<Vec<crate::contracts::dto::AutomationRuleDto>> {
    state.store.list_rules().map_err(Into::into)
}

/// Creates or updates an automation rule after validating any regex and transform kind.
///
/// - **Parameters:** `rule` — rule definition (updates existing row when `id` is `Some`).
/// - **Returns:** Saved `AutomationRuleDto`.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "rule_saved"`).
/// - **Errors:** `InvalidInput` (empty name, bad regex, unknown transform), `ItemNotFound`, or storage errors.
#[tauri::command]
pub fn rules_upsert(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    rule: crate::contracts::dto::AutomationRuleInputDto,
) -> CmdResult<crate::contracts::dto::AutomationRuleDto> {
    let (dto, rev) = state
        .store
        .upsert_rule(&rule, state.clock.now_millis())?;
    emit_settings(&app, rev, "rule_saved");
    Ok(dto)
}

/// Enables or disables an existing automation rule.
///
/// - **Parameters:** `id` — rule public ID; `enabled` — target state.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "rule_toggled"`).
/// - **Errors:** `ItemNotFound` or storage errors.
#[tauri::command]
pub fn rules_toggle(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
    enabled: bool,
) -> CmdResult<u64> {
    let rev = state
        .store
        .toggle_rule(&id, enabled, state.clock.now_millis())?;
    emit_settings(&app, rev, "rule_toggled");
    Ok(rev)
}

/// Deletes an automation rule by its public ID.
///
/// - **Parameters:** `id` — rule public ID.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_SETTINGS_CHANGED` (`reason = "rule_deleted"`).
/// - **Errors:** `ItemNotFound` or storage errors.
#[tauri::command]
pub fn rules_delete(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
) -> CmdResult<u64> {
    let rev = state.store.delete_rule(&id)?;
    emit_settings(&app, rev, "rule_deleted");
    Ok(rev)
}

/// Exports active clipboard items and settings to an encrypted `age` backup archive.
///
/// - **Parameters:** `destination` — output file path; `passphrase` — encryption passphrase (min 8 chars).
/// - **Returns:** `BackupSummaryDto` describing the created archive.
/// - **Events emitted:** None.
/// - **Errors:** `InvalidInput` if passphrase is too short, or storage/IO errors.
#[tauri::command]
pub fn backup_export(
    state: State<'_, Arc<AppState>>,
    destination: String,
    passphrase: String,
) -> CmdResult<BackupSummaryDto> {
    let path = PathBuf::from(destination);
    state
        .store
        .export_backup(&path, &passphrase, state.clock.now_millis())
        .map_err(Into::into)
}

/// Decrypts and inspects an encrypted `age` backup file without modifying the database.
///
/// - **Parameters:** `source` — backup file path; `passphrase` — decryption passphrase.
/// - **Returns:** `BackupSummaryDto` with version and item counts.
/// - **Events emitted:** None.
/// - **Errors:** `InvalidInput`, `PermissionRequired` (wrong passphrase), or IO errors.
#[tauri::command]
pub fn backup_inspect(
    state: State<'_, Arc<AppState>>,
    source: String,
    passphrase: String,
) -> CmdResult<BackupSummaryDto> {
    let path = PathBuf::from(source);
    state
        .store
        .inspect_backup(&path, &passphrase)
        .map_err(Into::into)
}

/// Restores items and settings from an encrypted `age` backup archive, skipping duplicates.
///
/// - **Parameters:** `source` — backup file path; `passphrase` — decryption passphrase.
/// - **Returns:** `BackupRestoreResultDto` with restored/skipped counts and revision.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` and `EVENT_SETTINGS_CHANGED` (`reason = "backup_restore"`).
/// - **Errors:** `InvalidInput`, `PermissionRequired` (wrong passphrase), or storage errors.
#[tauri::command]
pub fn backup_restore(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    source: String,
    passphrase: String,
) -> CmdResult<BackupRestoreResultDto> {
    let path = PathBuf::from(source);
    let res = state
        .store
        .restore_backup(&path, &passphrase, state.clock.now_millis())?;
    emit_history(&app, res.revision, "backup_restore");
    emit_settings(&app, res.revision, "backup_restore");
    Ok(res)
}

/// Exports active clipboard items to an Excel-compatible UTF-8 (with BOM) CSV file.
///
/// - **Parameters:** `destination` — output CSV path; `include_sensitive` — whether to include sensitive items.
/// - **Returns:** Number of exported rows.
/// - **Events emitted:** None.
/// - **Errors:** Storage/IO errors.
#[tauri::command]
pub fn export_csv(
    state: State<'_, Arc<AppState>>,
    destination: String,
    include_sensitive: bool,
) -> CmdResult<usize> {
    let path = PathBuf::from(destination);
    state
        .store
        .export_csv(&path, include_sensitive)
        .map_err(Into::into)
}

/// Wipes all clipboard items, attachments, search index rows, exclusions, and preferences,
/// then restores default settings.
///
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED`, `EVENT_SETTINGS_CHANGED`, and `EVENT_MONITORING_CHANGED` (`reason = "reset"`).
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn data_full_reset(app: AppHandle, state: State<'_, Arc<AppState>>) -> CmdResult<u64> {
    let rev = state.store.full_reset(state.clock.now_millis())?;
    emit_history(&app, rev, "reset");
    emit_settings(&app, rev, "reset");
    emit_monitoring(&app, rev, "reset");
    Ok(rev)
}

/// Reports OS-specific capabilities supported by the current platform adapter.
///
/// - **Returns:** `PlatformCapabilitiesDto`.
/// - **Events emitted:** None.
#[tauri::command]
pub fn platform_capabilities(state: State<'_, Arc<AppState>>) -> PlatformCapabilitiesDto {
    state.platform.capabilities.capabilities()
}

/// Hides the Quick Paste overlay window if it exists.
#[tauri::command]
pub fn window_hide_quick_paste(app: AppHandle) {
    if let Some(qp) = app.get_webview_window("quick-paste") {
        let _ = qp.hide();
    }
}

/// Restores, shows, and focuses the main ClipVault window if it exists.
#[tauri::command]
pub fn window_open_main(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

// ---------------------------------------------------------------------------
// P1: Collections, Snippets & Transformations
// ---------------------------------------------------------------------------

/// Lists all collections with their assigned item counts.
///
/// - **Returns:** `Vec<CollectionDto>` ordered by name.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn collections_list(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<Vec<crate::contracts::dto::CollectionDto>> {
    state.store.list_collections().map_err(Into::into)
}

/// Creates a new named collection with an optional hex/label color.
///
/// - **Parameters:** `name` — 1..=80 chars; `color` — optional UI color token.
/// - **Returns:** Created `CollectionDto`.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "collection_created"`).
/// - **Errors:** `InvalidInput` or storage errors.
#[tauri::command]
pub fn collections_create(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    name: String,
    color: Option<String>,
) -> CmdResult<crate::contracts::dto::CollectionDto> {
    let (dto, rev) =
        state
            .store
            .create_collection(&name, color.as_deref(), state.clock.now_millis())?;
    emit_history(&app, rev, "collection_created");
    Ok(dto)
}

/// Deletes a collection by its public ID (does not delete the clipboard items themselves).
///
/// - **Parameters:** `id` — collection public ID.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "collection_deleted"`).
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn collections_delete(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
) -> CmdResult<u64> {
    let rev = state.store.delete_collection(&id)?;
    emit_history(&app, rev, "collection_deleted");
    Ok(rev)
}

/// Lists all editable snippets ordered by pinned state and last update time.
///
/// - **Returns:** `Vec<SnippetDto>`.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn snippets_list(
    state: State<'_, Arc<AppState>>,
) -> CmdResult<Vec<crate::contracts::dto::SnippetDto>> {
    state.store.list_snippets().map_err(Into::into)
}

/// Creates or updates a reusable snippet template.
///
/// - **Parameters:** `id` — optional existing public ID; `title`, `body`, `tags`, `is_pinned`.
/// - **Returns:** Saved `SnippetDto` with extracted template variables.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "snippet_saved"`).
/// - **Errors:** `InvalidInput` (empty title), `ItemNotFound`, or storage errors.
#[tauri::command]
pub fn snippets_upsert(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: Option<String>,
    title: String,
    body: String,
    tags: Vec<String>,
    is_pinned: bool,
) -> CmdResult<crate::contracts::dto::SnippetDto> {
    let (dto, rev) = state.store.upsert_snippet(
        id.as_deref(),
        &title,
        &body,
        &tags,
        is_pinned,
        state.clock.now_millis(),
    )?;
    emit_history(&app, rev, "snippet_saved");
    Ok(dto)
}

/// Deletes a snippet by its public ID.
///
/// - **Parameters:** `id` — snippet public ID.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "snippet_deleted"`).
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn snippets_delete(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
) -> CmdResult<u64> {
    let rev = state.store.delete_snippet(&id)?;
    emit_history(&app, rev, "snippet_deleted");
    Ok(rev)
}

/// Renders a snippet template by substituting `{{var}}` placeholders from `values`.
#[tauri::command]
pub fn snippet_render(
    template: String,
    values: std::collections::HashMap<String, String>,
) -> String {
    crate::core::snippets::render_template(&template, &values)
}

/// Applies a pure text transformation (e.g. case conversion, trimming, JSON formatting).
///
/// - **Parameters:** `input` — source text; `kind` — transformation to apply.
/// - **Returns:** Transformed string.
/// - **Errors:** Transformation errors mapped to `PublicError`.
#[tauri::command]
pub fn transform_text(
    input: String,
    kind: crate::core::transformations::TransformKind,
) -> CmdResult<String> {
    crate::core::transformations::apply_transform(&input, kind).map_err(Into::into)
}

/// Returns the public IDs of collections assigned to a clipboard item.
///
/// - **Parameters:** `item_id` — clipboard item public ID.
/// - **Returns:** `Vec<String>` of collection public IDs.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn item_collections_get(
    state: State<'_, Arc<AppState>>,
    item_id: String,
) -> CmdResult<Vec<String>> {
    state.store.get_item_collections(&item_id).map_err(Into::into)
}

/// Assigns or unassigns a clipboard item from a collection.
///
/// - **Parameters:** `item_id`, `collection_id`, `assigned` (`true` to add, `false` to remove).
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "item_collection_updated"`).
/// - **Errors:** `ItemNotFound` or storage errors.
#[tauri::command]
pub fn item_collection_set(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    collection_id: String,
    assigned: bool,
) -> CmdResult<u64> {
    let rev = state
        .store
        .set_item_collection(&item_id, &collection_id, assigned)?;
    emit_history(&app, rev, "item_collection_updated");
    Ok(rev)
}

/// Lists normalized tags attached to a clipboard item.
///
/// - **Parameters:** `item_id` — clipboard item public ID.
/// - **Returns:** `Vec<String>` of tag names.
/// - **Events emitted:** None.
/// - **Errors:** Storage/database errors.
#[tauri::command]
pub fn item_tags_get(state: State<'_, Arc<AppState>>, item_id: String) -> CmdResult<Vec<String>> {
    state.store.get_item_tags(&item_id).map_err(Into::into)
}

/// Adds a normalized lowercase tag to a clipboard item.
///
/// - **Parameters:** `item_id` — clipboard item public ID; `tag` — 1..=40 chars.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "item_tag_added"`).
/// - **Errors:** `InvalidInput`, `ItemNotFound`, or storage errors.
#[tauri::command]
pub fn item_tag_add(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    tag: String,
) -> CmdResult<u64> {
    let rev = state.store.add_item_tag(&item_id, &tag)?;
    emit_history(&app, rev, "item_tag_added");
    Ok(rev)
}

/// Removes a tag association from a clipboard item.
///
/// - **Parameters:** `item_id` — clipboard item public ID; `tag` — tag name to remove.
/// - **Returns:** New store revision number.
/// - **Events emitted:** `EVENT_HISTORY_CHANGED` (`reason = "item_tag_removed"`).
/// - **Errors:** `ItemNotFound` or storage errors.
#[tauri::command]
pub fn item_tag_remove(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    item_id: String,
    tag: String,
) -> CmdResult<u64> {
    let rev = state.store.remove_item_tag(&item_id, &tag)?;
    emit_history(&app, rev, "item_tag_removed");
    Ok(rev)
}

/// Returns the current vault lock state and protection mode (`os_protected` or `passphrase`).
#[tauri::command]
pub fn vault_status(state: State<'_, Arc<AppState>>) -> crate::contracts::dto::VaultStatusDto {
    state.vault_status()
}

/// Locks the vault by clearing in-memory decryption keys and pausing sensitive reads.
///
/// - **Returns:** Updated `VaultStatusDto`.
/// - **Events emitted:** `EVENT_MONITORING_CHANGED` (`reason = "vault_locked"`).
#[tauri::command]
pub fn vault_lock(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> crate::contracts::dto::VaultStatusDto {
    let status = state.lock_vault();
    emit_monitoring(&app, state.store.current_revision(), "vault_locked");
    status
}

/// Unlocks the vault by loading `vault.bootstrap.json` and unwrapping the master keys.
///
/// - **Parameters:** `passphrase` — required when protection mode is `passphrase`; ignored for `os_protected`.
/// - **Returns:** Updated `VaultStatusDto`.
/// - **Events emitted:** `EVENT_MONITORING_CHANGED` (`reason = "vault_unlocked"`).
/// - **Errors:** `StorageUnavailable` if manifest is missing, or authentication/decryption errors.
#[tauri::command]
pub fn vault_unlock(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    passphrase: Option<String>,
) -> CmdResult<crate::contracts::dto::VaultStatusDto> {
    let paths = crate::storage::paths::AppPaths::resolve_default()?;
    let manifest_path = paths.root_dir.join("vault.bootstrap.json");
    let manifest = crate::storage::encryption::bootstrap::VaultBootstrap::load(&manifest_path)?
        .ok_or_else(|| {
            PublicError::new(
                crate::contracts::error::ErrorCode::StorageUnavailable,
                "Vault manifest not found.",
                false,
            )
        })?;
    let keys = manifest.unlock(passphrase.as_deref())?;
    *state.vault_mode.lock() = Some(match manifest.mode {
        crate::storage::encryption::bootstrap::ProtectionMode::OsProtected => {
            "os_protected".to_string()
        }
        crate::storage::encryption::bootstrap::ProtectionMode::Passphrase => {
            "passphrase".to_string()
        }
    });
    let status = state.unlock_vault(manifest.vault_id, Arc::new(keys));
    emit_monitoring(&app, state.store.current_revision(), "vault_unlocked");
    Ok(status)
}

/// Switches the vault's key-wrapping protection mode between `os_protected` and `passphrase`.
///
/// Re-authenticates against the current manifest before atomically replacing it.
///
/// - **Parameters:** `target_mode` (`"passphrase"` or `"os_protected"`), `current_passphrase`, `new_passphrase`.
/// - **Returns:** Updated `VaultStatusDto`.
/// - **Events emitted:** `EVENT_MONITORING_CHANGED` (`reason = "vault_mode_changed"`).
/// - **Errors:** `StorageUnavailable`, `InvalidInput`, or authentication/key-wrap errors.
#[tauri::command]
pub fn vault_change_protection(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    target_mode: String,
    current_passphrase: Option<String>,
    new_passphrase: Option<String>,
) -> CmdResult<crate::contracts::dto::VaultStatusDto> {
    use crate::storage::encryption::bootstrap::{ProtectionMode, VaultBootstrap};
    use crate::storage::encryption::keys::KdfParams;

    let paths = crate::storage::paths::AppPaths::resolve_default()?;
    let manifest_path = paths.root_dir.join("vault.bootstrap.json");
    let current = VaultBootstrap::load(&manifest_path)?.ok_or_else(|| {
        PublicError::new(
            crate::contracts::error::ErrorCode::StorageUnavailable,
            "Vault manifest not found.",
            false,
        )
    })?;

    // Re-authenticate against current wrapper before transitioning (fail closed).
    let keys = current.unlock(current_passphrase.as_deref())?;
    let next_manifest = match target_mode.as_str() {
        "passphrase" => {
            let pw = new_passphrase.as_deref().unwrap_or("");
            VaultBootstrap::provision_passphrase(
                current.vault_id.clone(),
                &keys,
                pw,
                KdfParams::default(),
            )?
        }
        "os_protected" => VaultBootstrap::provision_os_protected(current.vault_id.clone(), &keys)?,
        _ => {
            return Err(PublicError::new(
                crate::contracts::error::ErrorCode::InvalidInput,
                "Unsupported protection mode.",
                false,
            ))
        }
    };

    // Atomic replacement: old OS wrapper is completely overwritten when switching to passphrase mode.
    next_manifest.save_atomic(&manifest_path)?;
    *state.vault_mode.lock() = Some(match next_manifest.mode {
        ProtectionMode::OsProtected => "os_protected".to_string(),
        ProtectionMode::Passphrase => "passphrase".to_string(),
    });
    emit_monitoring(&app, state.store.current_revision(), "vault_mode_changed");
    Ok(state.vault_status())
}
