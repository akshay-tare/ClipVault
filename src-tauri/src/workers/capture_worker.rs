//! Background clipboard capture worker thread for ClipVault.
//!
//! Listens for OS clipboard change notifications, enforces privacy and vault-lock
//! gates before reading payloads, prioritizes file references and images over
//! plain text fallbacks, evaluates automation rules, deduplicates/stores captures
//! in SQLCipher, runs periodic retention cleanup, and emits revision-only events.

use crate::app::state::AppState;
use crate::contracts::dto::FormatKind;
use crate::contracts::events::{RevisionEvent, EVENT_HISTORY_CHANGED, EVENT_MONITORING_CHANGED};
use crate::core::clipboard::classification::{build_title_and_preview, classify_text};
use crate::core::clipboard::deduplication::{compute_payload_hash, compute_text_hash};
use crate::core::privacy::policy::{evaluate_capture_gate, GateDecision};
use crate::core::privacy::sensitive_content::looks_like_sensitive_secret;
use crate::storage::repository::InsertCaptureInput;
use arboard::Clipboard;
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use tauri::{AppHandle, Emitter};

/// Upper bound on decoded image pixels (width × height) to guard against huge clipboard bitmaps.
const MAX_IMAGE_PIXELS: u64 = 64_000_000;

/// Spawns the dedicated `"clipvault-capture-worker"` background thread.
///
/// Inputs:
/// - `app`: Tauri application handle used to emit revision-only invalidation events.
/// - `state`: shared [`AppState`] providing settings, store, watcher, and shutdown flags.
///
/// Shutdown semantics: the loop checks `state.shutdown` both before waiting and
/// immediately after waking from `wait_for_change(1500)`, so setting `shutdown = true`
/// causes the thread to exit cleanly within at most ~1.5 seconds (or immediately on
/// the next clipboard event).
pub fn spawn_capture_worker(app: AppHandle, state: Arc<AppState>) {
    thread::Builder::new()
        .name("clipvault-capture-worker".to_string())
        .spawn(move || {
            let mut clipboard = match Clipboard::new() {
                Ok(cb) => cb,
                Err(_) => {
                    state.set_storage_error(Some("Clipboard interface unavailable.".to_string()));
                    let _ = app.emit(
                        EVENT_MONITORING_CHANGED,
                        RevisionEvent {
                            revision: state.store.current_revision(),
                            reason: "clipboard_unavailable".to_string(),
                        },
                    );
                    return;
                }
            };

            let mut last_seen_hash: Option<String> = None;
            let mut last_seq: Option<u32> = state.platform.watcher.sequence_number();
            let mut last_cleanup_ms = state.clock.now_millis();

            // Cooperative shutdown loop: exits cleanly once `state.shutdown` is set.
            while !state.shutdown.load(Ordering::Relaxed) {
                let changed = state.platform.watcher.wait_for_change(1500);
                if state.shutdown.load(Ordering::Relaxed) {
                    break;
                }

                let now_ms = state.clock.now_millis();

                // Periodic retention cleanup every 15 minutes
                if now_ms - last_cleanup_ms > 900_000 {
                    if let Ok(settings) = state.store.get_settings() {
                        if let Ok(count) = state.store.run_retention_cleanup(&settings, now_ms) {
                            if count > 0 {
                                let _ = app.emit(
                                    EVENT_HISTORY_CHANGED,
                                    RevisionEvent {
                                        revision: state.store.current_revision(),
                                        reason: "retention_cleanup".to_string(),
                                    },
                                );
                            }
                        }
                    }
                    last_cleanup_ms = now_ms;
                }

                let current_seq = state.platform.watcher.sequence_number();
                if !changed && current_seq.is_some() && current_seq == last_seq {
                    continue;
                }

                let settings = match state.store.get_settings() {
                    Ok(s) => s,
                    Err(_) => continue,
                };

                if !state.is_vault_unlocked() {
                    continue;
                }

                let paused = state.paused.load(Ordering::Relaxed);
                let private_mode = state.private_mode.load(Ordering::Relaxed);
                let source_app = state.platform.focus.get_foreground_source_app();
                let exclusions = state.store.list_exclusions().unwrap_or_default();

                // Early privacy gate before reading payload
                let is_confidential = state.platform.watcher.is_confidential();
                let decision = evaluate_capture_gate(
                    &settings,
                    paused,
                    private_mode,
                    is_confidential,
                    source_app.as_ref(),
                    &exclusions,
                );
                if decision != GateDecision::Allow {
                    last_seq = current_seq;
                    continue;
                }

                // Prefer file references (CF_HDROP), then images (before text, since browsers
                // often place both image bytes and an image URL/text fallback on the clipboard).
                let capture_result = if settings.capture_files {
                    state.platform.watcher.read_file_references().map(|paths| {
                        build_file_ref_capture(
                            paths,
                            &settings,
                            source_app.clone(),
                            now_ms,
                            &mut last_seen_hash,
                        )
                    })
                } else {
                    None
                };

                let capture_result = match capture_result {
                    Some(Some(input)) => Some(Some(input)),
                    Some(None) => continue,
                    None if settings.capture_images => match clipboard.get_image() {
                        Ok(img) => Some(build_image_capture(
                            img.width,
                            img.height,
                            &img.bytes,
                            &settings,
                            source_app.clone(),
                            now_ms,
                            &state,
                            &mut last_seen_hash,
                        )),
                        Err(_) => None,
                    },
                    None => None,
                };

                let capture_result = match capture_result {
                    Some(Some(input)) => Some(input),
                    Some(None) => continue,
                    None if settings.capture_text => match clipboard.get_text() {
                        Ok(text) if !text.is_empty() => build_text_capture(
                            text,
                            &settings,
                            source_app,
                            now_ms,
                            &state,
                            &mut last_seen_hash,
                        ),
                        _ => None,
                    },
                    None => None,
                };

                let Some(mut input) = capture_result else {
                    continue;
                };
                last_seq = current_seq;

                // Automation rule execution order:
                // 1. Evaluate enabled rules (by repository priority order).
                // 2. If any rule requests `skip`, drop the capture before persisting.
                // 3. Otherwise apply text transformation (if not sensitive) and recompute hash/metadata.
                // 4. Insert the item, then apply post-insert flags (`pin`, `favorite`, `tags`).
                let rules = state.store.list_rules().unwrap_or_default();
                let outcome = crate::core::rules::evaluate_rules(
                    &rules,
                    input.format_kind,
                    input.source_app.as_ref().map(|a| a.display_name.as_str()),
                    input.text_value.as_deref(),
                );
                if outcome.skip {
                    state.increment_skipped();
                    continue;
                }
                if let Some(transform) = outcome.transform {
                    if !input.is_sensitive {
                        if let Some(ref original) = input.text_value {
                            if let Ok(transformed) =
                                crate::core::transformations::apply_transform(original, transform)
                            {
                                input.payload_hash =
                                    compute_text_hash(input.format_kind, &transformed);
                                input.size_bytes = transformed.len() as i64;
                                input.char_count = transformed.chars().count() as i64;
                                let (title, preview) =
                                    build_title_and_preview(&transformed, 80, 180);
                                input.title = title;
                                input.preview_text = preview;
                                input.text_value = Some(transformed);
                            }
                        }
                    }
                }

                match state.store.insert_capture(input) {
                    Ok((id, mut rev)) => {
                        if outcome.pin {
                            if let Ok(r) = state.store.set_pinned(&id, true) {
                                rev = r;
                            }
                        }
                        if outcome.favorite {
                            if let Ok(r) = state.store.set_favorite(&id, true) {
                                rev = r;
                            }
                        }
                        for tag in &outcome.tags {
                            if let Ok(r) = state.store.add_item_tag(&id, tag) {
                                rev = r;
                            }
                        }
                        state.set_storage_error(None);
                        let _ = app.emit(
                            EVENT_HISTORY_CHANGED,
                            RevisionEvent {
                                revision: rev,
                                reason: "captured".to_string(),
                            },
                        );
                    }
                    Err(err) => {
                        state.set_storage_error(Some(err.to_string()));
                        let _ = app.emit(
                            EVENT_MONITORING_CHANGED,
                            RevisionEvent {
                                revision: state.store.current_revision(),
                                reason: "storage_error".to_string(),
                            },
                        );
                    }
                }
            }
        })
        .expect("failed to spawn capture worker thread");
}

/// Validates, classifies, deduplicates, and masks a captured text payload.
///
/// Inputs:
/// - `text`: raw UTF-8 text read from the clipboard.
/// - `settings`: active user settings (size limit, credential skipping, duplicate policy).
/// - `source_app`: best-effort foreground application metadata.
/// - `now_ms`: capture timestamp in Unix epoch milliseconds.
/// - `state`: shared [`AppState`] used for `suppressed_hash` and `skipped_count`.
/// - `last_seen_hash`: mutable hash of the previous captured item to suppress consecutive duplicates.
///
/// Outputs: `Some(InsertCaptureInput)` ready for persistence, or `None` if skipped/suppressed.
fn build_text_capture(
    text: String,
    settings: &crate::core::settings::models::AppSettings,
    source_app: Option<crate::core::clipboard::models::SourceAppInfo>,
    now_ms: i64,
    state: &AppState,
    last_seen_hash: &mut Option<String>,
) -> Option<InsertCaptureInput> {
    let size_bytes = text.len() as i64;
    if size_bytes > settings.max_text_bytes as i64 {
        state.increment_skipped();
        return None;
    }

    let format_kind = classify_text(&text);
    let hash = compute_text_hash(format_kind, &text);

    if let Some(ref suppressed) = *state.suppressed_hash.lock() {
        if suppressed == &hash {
            *last_seen_hash = Some(hash);
            return None;
        }
    }
    if last_seen_hash.as_deref() == Some(hash.as_str()) {
        return None;
    }
    *last_seen_hash = Some(hash.clone());

    let is_sensitive = looks_like_sensitive_secret(&text);
    if settings.skip_likely_credentials && is_sensitive {
        state.increment_skipped();
        return None;
    }

    let (title, preview_text) = if is_sensitive {
        ("Sensitive item (masked)".to_string(), "••••••••••••".to_string())
    } else {
        build_title_and_preview(&text, 80, 180)
    };

    let char_count = text.chars().count() as i64;
    let mime_type = match format_kind {
        FormatKind::Url => "text/uri-list",
        FormatKind::Code => "text/plain; charset=utf-8",
        _ => "text/plain",
    }
    .to_string();

    Some(InsertCaptureInput {
        format_kind,
        title,
        preview_text,
        mime_type,
        payload_hash: hash,
        size_bytes,
        char_count,
        is_sensitive,
        source_app,
        text_value: Some(text),
        image_bytes: None,
        image_width: None,
        image_height: None,
        keep_duplicates: settings.keep_duplicates,
        now_ms,
    })
}

/// Validates dimensions, deduplicates, and PNG-encodes a captured RGBA clipboard image.
///
/// Inputs:
/// - `width` / `height`: image dimensions in pixels.
/// - `rgba_bytes`: raw RGBA8 pixel buffer from `arboard`.
/// - `settings`: active user settings (max PNG byte size and duplicate policy).
/// - `source_app`: best-effort foreground application metadata.
/// - `now_ms`: capture timestamp in Unix epoch milliseconds.
/// - `state`: shared [`AppState`] used to increment `skipped_count` on limit/encode failures.
/// - `last_seen_hash`: mutable hash of the previous captured item to suppress consecutive duplicates.
///
/// Outputs: `Some(InsertCaptureInput)` containing PNG bytes, or `None` if invalid/too large/duplicate.
#[allow(clippy::too_many_arguments)]
fn build_image_capture(
    width: usize,
    height: usize,
    rgba_bytes: &[u8],
    settings: &crate::core::settings::models::AppSettings,
    source_app: Option<crate::core::clipboard::models::SourceAppInfo>,
    now_ms: i64,
    state: &AppState,
    last_seen_hash: &mut Option<String>,
) -> Option<InsertCaptureInput> {
    if width == 0 || height == 0 {
        return None;
    }
    let pixels = (width as u64).saturating_mul(height as u64);
    if pixels > MAX_IMAGE_PIXELS {
        state.increment_skipped();
        return None;
    }
    let expected_len = pixels.saturating_mul(4) as usize;
    if rgba_bytes.len() < expected_len {
        return None;
    }

    let hash = compute_payload_hash(FormatKind::Image, rgba_bytes);
    if last_seen_hash.as_deref() == Some(hash.as_str()) {
        return None;
    }
    *last_seen_hash = Some(hash.clone());

    let mut png_bytes = Vec::new();
    let encoder = PngEncoder::new(&mut png_bytes);
    if encoder
        .write_image(
            &rgba_bytes[..expected_len],
            width as u32,
            height as u32,
            ExtendedColorType::Rgba8,
        )
        .is_err()
    {
        state.increment_skipped();
        return None;
    }

    if png_bytes.len() as u64 > settings.max_image_bytes as u64 {
        state.increment_skipped();
        return None;
    }

    let size_bytes = png_bytes.len() as i64;
    let title = format!("Image ({width} × {height})");
    let preview_text = format!("PNG image · {} × {} · {} bytes", width, height, size_bytes);

    Some(InsertCaptureInput {
        format_kind: FormatKind::Image,
        title,
        preview_text,
        mime_type: "image/png".to_string(),
        payload_hash: hash,
        size_bytes,
        char_count: 0,
        is_sensitive: false,
        source_app,
        text_value: None,
        image_bytes: Some(png_bytes),
        image_width: Some(width as i64),
        image_height: Some(height as i64),
        keep_duplicates: settings.keep_duplicates,
        now_ms,
    })
}

/// Builds a [`FormatKind::FileRef`] capture from copied OS file paths (`CF_HDROP`).
///
/// Inputs:
/// - `paths`: list of file/folder paths read from the clipboard.
/// - `settings`: active user settings (duplicate policy).
/// - `source_app`: best-effort foreground application metadata.
/// - `now_ms`: capture timestamp in Unix epoch milliseconds.
/// - `last_seen_hash`: mutable hash of the previous captured item to suppress consecutive duplicates.
///
/// Outputs: `Some(InsertCaptureInput)` with newline-joined paths, or `None` if empty or duplicate.
fn build_file_ref_capture(
    paths: Vec<String>,
    settings: &crate::core::settings::models::AppSettings,
    source_app: Option<crate::core::clipboard::models::SourceAppInfo>,
    now_ms: i64,
    last_seen_hash: &mut Option<String>,
) -> Option<InsertCaptureInput> {
    if paths.is_empty() {
        return None;
    }
    let joined = paths.join("\n");
    let hash = compute_text_hash(FormatKind::FileRef, &joined);
    if last_seen_hash.as_deref() == Some(hash.as_str()) {
        return None;
    }
    *last_seen_hash = Some(hash.clone());

    let title = if paths.len() == 1 {
        std::path::Path::new(&paths[0])
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| paths[0].clone())
    } else {
        format!("{} files", paths.len())
    };
    let preview_text = paths
        .iter()
        .take(2)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let size_bytes = joined.len() as i64;
    let char_count = joined.chars().count() as i64;

    Some(InsertCaptureInput {
        format_kind: FormatKind::FileRef,
        title,
        preview_text,
        mime_type: "text/uri-list".to_string(),
        payload_hash: hash,
        size_bytes,
        char_count,
        is_sensitive: false,
        source_app,
        text_value: Some(joined),
        image_bytes: None,
        image_width: None,
        image_height: None,
        keep_duplicates: settings.keep_duplicates,
        now_ms,
    })
}
