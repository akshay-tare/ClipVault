//! Primary persistence repository (`Store`) for ClipVault.
//!
//! Wraps a single `Mutex<Connection>` to SQLite/SQLCipher so all writes, FTS5
//! indexing, attachment I/O, retention cleanup, CSV exports, and encrypted `age`
//! backups are safely serialized. Every mutation bumps a monotonic `revision`
//! counter used by Tauri events to keep frontend windows in sync.

use crate::contracts::dto::{
    BackupRestoreResultDto, BackupSummaryDto, ClipboardItemDetailDto, ClipboardItemSummaryDto,
    CollectionDto, FormatKind, HistoryFilterDto, HistoryPageDto, PrivacyExclusionDto, SearchMode,
    SearchRequestDto, SearchResultDto, SnippetDto, SortBy, StorageUsageDto,
};
use crate::core::clipboard::classification::{build_title_and_preview, truncate_chars};
use crate::core::clipboard::deduplication::compute_payload_hash;
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::error::{CoreError, CoreResult};
use crate::core::search::regex_filter::{
    build_fts_query, compile_safe_regex, MAX_REGEX_SCAN_ITEMS,
};
use crate::core::settings::models::AppSettings;
use crate::core::settings::validation::validate_settings;
use crate::storage::database::CURRENT_SCHEMA_VERSION;
use crate::storage::encryption::envelope::{decrypt_object, encrypt_object};
use crate::storage::encryption::keys::VaultKeys;
use crate::storage::paths::AppPaths;
use crate::support::ids::new_public_id;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Key in the `preferences` table storing serialized `AppSettings` JSON.
const SETTINGS_KEY: &str = "app_settings";

/// Thread-safe repository owning ClipVault's single SQLite writer connection,
/// resolved filesystem paths, change revision counter, and optional vault keys.
pub struct Store {
    conn: Mutex<Connection>,
    paths: AppPaths,
    revision: AtomicU64,
    encryption_ctx: Mutex<Option<(String, Arc<VaultKeys>)>>,
}

/// Input payload describing a single clipboard capture to insert or deduplicate.
#[derive(Debug, Clone)]
pub struct InsertCaptureInput {
    pub format_kind: FormatKind,
    pub title: String,
    pub preview_text: String,
    pub mime_type: String,
    pub payload_hash: String,
    pub size_bytes: i64,
    pub char_count: i64,
    pub is_sensitive: bool,
    pub source_app: Option<SourceAppInfo>,
    pub text_value: Option<String>,
    pub image_bytes: Option<Vec<u8>>,
    pub image_width: Option<i64>,
    pub image_height: Option<i64>,
    pub keep_duplicates: bool,
    pub now_ms: i64,
}

/// Serializable representation of one active clipboard item inside an `age` backup archive.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupRecord {
    public_id: String,
    format_kind: FormatKind,
    title: String,
    preview_text: String,
    mime_type: String,
    payload_hash: String,
    size_bytes: i64,
    char_count: i64,
    captured_at: i64,
    last_copied_at: i64,
    last_used_at: Option<i64>,
    copy_count: i64,
    use_count: i64,
    source_platform: Option<String>,
    source_app_key: Option<String>,
    source_display_name: Option<String>,
    is_pinned: bool,
    is_favorite: bool,
    is_sensitive: bool,
    text_value: Option<String>,
    image_base64: Option<String>,
    image_width: Option<i64>,
    image_height: Option<i64>,
}

/// Top-level JSON envelope encrypted inside a `.cvbak.age` backup archive.
/// Format version `1` carries schema version, creation timestamp, optional
/// settings, and all active (non-trashed) `BackupRecord` entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupPackage {
    format_version: u32,
    schema_version: u32,
    created_at: i64,
    encrypted: bool,
    settings: Option<AppSettings>,
    items: Vec<BackupRecord>,
}

impl Store {
    /// Creates a new `Store` wrapping an open SQLite connection and `AppPaths`.
    /// Starts the revision counter at `1` with no active attachment encryption keys.
    pub fn new(conn: Connection, paths: AppPaths) -> Self {
        Self {
            conn: Mutex::new(conn),
            paths,
            revision: AtomicU64::new(1),
            encryption_ctx: Mutex::new(None),
        }
    }

    /// Installs the unlocked vault ID and keys used to encrypt/decrypt `CVE1` attachments.
    pub fn set_encryption_context(&self, vault_id: String, keys: Arc<VaultKeys>) {
        *self.encryption_ctx.lock() = Some((vault_id, keys));
    }

    /// Clears in-memory vault encryption keys when the vault is locked.
    pub fn clear_encryption_context(&self) {
        *self.encryption_ctx.lock() = None;
    }

    /// Writes an attachment file atomically (`*.bin.tmp` then rename).
    /// When the vault encryption context is active, encrypts bytes into a `CVE1` envelope.
    fn write_attachment_bytes(&self, rel_path: &str, object_id: &str, bytes: &[u8]) -> CoreResult<()> {
        let full_path = self.paths.attachments_dir.join(rel_path);
        let payload = if let Some((ref vault_id, ref keys)) = *self.encryption_ctx.lock() {
            encrypt_object(keys, vault_id, object_id, "attachment", bytes)?
        } else {
            bytes.to_vec()
        };
        // Stage to a temporary sibling file and rename so partial writes never corrupt storage.
        let tmp_path = full_path.with_extension("bin.tmp");
        fs::write(&tmp_path, payload)
            .map_err(|e| CoreError::Storage(format!("Failed to stage attachment: {e}")))?;
        fs::rename(&tmp_path, &full_path)
            .map_err(|e| CoreError::Storage(format!("Failed to finalize attachment: {e}")))?;
        Ok(())
    }

    /// Reads an attachment file from disk, transparently decrypting `CVE1` envelopes.
    /// Legacy plaintext attachments (without the `CVE1` magic header) are returned as-is.
    ///
    /// # Errors
    /// Returns `CoreError::PermissionRequired` if a `CVE1` attachment is read while locked.
    fn read_attachment_bytes(&self, rel_path: &str) -> CoreResult<Vec<u8>> {
        let full_path = self.paths.attachments_dir.join(rel_path);
        let raw = fs::read(&full_path)
            .map_err(|e| CoreError::Storage(format!("Failed to read attachment: {e}")))?;
        // Detect encrypted ClipVault Envelope v1 (`CVE1` magic prefix).
        if raw.starts_with(b"CVE1") {
            let object_id = Path::new(rel_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(rel_path);
            let ctx = self.encryption_ctx.lock();
            let Some((ref vault_id, ref keys)) = *ctx else {
                return Err(CoreError::PermissionRequired(
                    "Vault is locked; cannot decrypt attachment.".into(),
                ));
            };
            decrypt_object(keys, vault_id, object_id, "attachment", &raw)
        } else {
            Ok(raw)
        }
    }

    /// Returns the current monotonic store revision number.
    pub fn current_revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    /// Atomically increments and returns the new store revision number.
    fn bump_revision(&self) -> u64 {
        self.revision.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// Loads persisted `AppSettings` from the `preferences` table, falling back
    /// to defaults if missing or unparseable.
    pub fn get_settings(&self) -> CoreResult<AppSettings> {
        let conn = self.conn.lock();
        let json: Option<String> = conn
            .query_row(
                "SELECT value_json FROM preferences WHERE key = ?1",
                [SETTINGS_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_db_err)?;

        let mut settings = match json {
            Some(raw) => serde_json::from_str::<AppSettings>(&raw).unwrap_or_default(),
            None => AppSettings::default(),
        };
        settings.revision = self.current_revision();
        Ok(settings)
    }

    /// Validates and persists `next` into the `preferences` table, bumping the revision.
    ///
    /// # Errors
    /// Returns validation errors or `CoreError::Storage` on serialization/DB failure.
    pub fn update_settings(&self, mut next: AppSettings, now_ms: i64) -> CoreResult<AppSettings> {
        validate_settings(&next)?;
        let json = serde_json::to_string(&next)
            .map_err(|e| CoreError::Storage(format!("Failed to serialize settings: {e}")))?;
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO preferences (key, value_json, updated_at, version)
             VALUES (?1, ?2, ?3, 1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![SETTINGS_KEY, json, now_ms],
        )
        .map_err(map_db_err)?;
        drop(conn);
        let rev = self.bump_revision();
        next.revision = rev;
        Ok(next)
    }

    /// Lists all privacy exclusion entries sorted alphabetically by display name.
    pub fn list_exclusions(&self) -> CoreResult<Vec<PrivacyExclusionDto>> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, platform, app_key, display_name, enabled
                 FROM privacy_exclusions
                 ORDER BY display_name ASC",
            )
            .map_err(map_db_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(PrivacyExclusionDto {
                    id: row.get(0)?,
                    platform: row.get(1)?,
                    app_key: row.get(2)?,
                    display_name: row.get(3)?,
                    enabled: row.get::<_, i64>(4)? != 0,
                })
            })
            .map_err(map_db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_db_err)?);
        }
        Ok(out)
    }

    /// Inserts or re-enables a privacy exclusion for `(platform, app_key)` and bumps the revision.
    ///
    /// # Errors
    /// Returns `CoreError::InvalidInput` if `app_key` or `display_name` is empty.
    pub fn add_exclusion(
        &self,
        platform: &str,
        app_key: &str,
        display_name: &str,
        now_ms: i64,
    ) -> CoreResult<(PrivacyExclusionDto, u64)> {
        let app_key = app_key.trim();
        let display_name = display_name.trim();
        if app_key.is_empty() || display_name.is_empty() {
            return Err(CoreError::InvalidInput(
                "Application identifier and name are required.".to_string(),
            ));
        }

        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO privacy_exclusions (platform, app_key, display_name, enabled, created_at)
             VALUES (?1, ?2, ?3, 1, ?4)
             ON CONFLICT(platform, app_key) DO UPDATE SET display_name = excluded.display_name, enabled = 1",
            params![platform, app_key, display_name, now_ms],
        )
        .map_err(map_db_err)?;
        let id: i64 = conn
            .query_row(
                "SELECT id FROM privacy_exclusions WHERE platform = ?1 AND app_key = ?2",
                params![platform, app_key],
                |row| row.get(0),
            )
            .map_err(map_db_err)?;
        drop(conn);
        let rev = self.bump_revision();
        Ok((
            PrivacyExclusionDto {
                id,
                platform: platform.to_string(),
                app_key: app_key.to_string(),
                display_name: display_name.to_string(),
                enabled: true,
            },
            rev,
        ))
    }

    /// Deletes a privacy exclusion row by its numeric ID and bumps the revision.
    pub fn remove_exclusion(&self, id: i64) -> CoreResult<u64> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM privacy_exclusions WHERE id = ?1", [id])
            .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Inserts a captured clipboard item inside a single SQLite transaction.
    ///
    /// When `input.keep_duplicates` is `false`, updates the existing matching row's
    /// timestamp and `copy_count` instead of creating a duplicate. Otherwise writes
    /// the item metadata, text payload or encrypted `CVE1` attachment, and FTS5 entry
    /// atomically. Sensitive items omit body text from the FTS5 index.
    ///
    /// Returns `(public_id, new_revision)`.
    pub fn insert_capture(&self, input: InsertCaptureInput) -> CoreResult<(String, u64)> {
        let mut conn = self.conn.lock();
        // Transaction boundary: keep source app upsert, item row, payload/attachment metadata,
        // and FTS5 index row strictly atomic.
        let tx = conn.transaction().map_err(map_db_err)?;

        let source_app_id = match &input.source_app {
            Some(src) => Some(upsert_source_app(&tx, src)?),
            None => None,
        };

        // Check exact duplicate when deduplication is enabled
        if !input.keep_duplicates {
            let existing: Option<(i64, String, Option<String>)> = tx
                .query_row(
                    "SELECT ci.id, ci.public_id, ip.text_value
                     FROM clipboard_items ci
                     LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                     WHERE ci.payload_hash = ?1
                       AND ci.format_kind = ?2
                       AND ci.deleted_at IS NULL
                     ORDER BY ci.last_copied_at DESC
                     LIMIT 1",
                    params![input.payload_hash, input.format_kind.as_str()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()
                .map_err(map_db_err)?;

            if let Some((item_id, public_id, existing_text)) = existing {
                let exact_match = match (&input.text_value, &existing_text) {
                    (Some(a), Some(b)) => a == b,
                    (None, None) => true,
                    _ => false,
                };
                if exact_match {
                    tx.execute(
                        "UPDATE clipboard_items
                         SET last_copied_at = ?1,
                             copy_count = copy_count + 1,
                             source_app_id = COALESCE(?2, source_app_id)
                         WHERE id = ?3",
                        params![input.now_ms, source_app_id, item_id],
                    )
                    .map_err(map_db_err)?;
                    tx.commit().map_err(map_db_err)?;
                    drop(conn);
                    let rev = self.bump_revision();
                    return Ok((public_id, rev));
                }
            }
        }

        let public_id = new_public_id();
        tx.execute(
            "INSERT INTO clipboard_items (
                public_id, format_kind, title, preview_text, payload_hash,
                size_bytes, char_count, captured_at, last_copied_at,
                copy_count, use_count, source_app_id, is_pinned, is_favorite, is_sensitive
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, 1, 0, ?9, 0, 0, ?10)",
            params![
                public_id,
                input.format_kind.as_str(),
                input.title,
                input.preview_text,
                input.payload_hash,
                input.size_bytes,
                input.char_count,
                input.now_ms,
                source_app_id,
                if input.is_sensitive { 1 } else { 0 },
            ],
        )
        .map_err(map_db_err)?;
        let item_id = tx.last_insert_rowid();

        if let Some(ref text) = input.text_value {
            tx.execute(
                "INSERT INTO item_payloads (item_id, format_name, mime_type, text_value, attachment_id, byte_length)
                 VALUES (?1, 'primary', ?2, ?3, NULL, ?4)",
                params![item_id, input.mime_type, text, input.size_bytes],
            )
            .map_err(map_db_err)?;
        } else if let Some(ref bytes) = input.image_bytes {
            let attach_public_id = new_public_id();
            let rel_path = format!("{attach_public_id}.bin");
            self.write_attachment_bytes(&rel_path, &attach_public_id, bytes)?;

            tx.execute(
                "INSERT INTO attachments (public_id, relative_path, content_hash, byte_length, mime_type, width, height, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    attach_public_id,
                    rel_path,
                    input.payload_hash,
                    bytes.len() as i64,
                    input.mime_type,
                    input.image_width,
                    input.image_height,
                    input.now_ms,
                ],
            )
            .map_err(map_db_err)?;
            let attach_id = tx.last_insert_rowid();

            tx.execute(
                "INSERT INTO item_payloads (item_id, format_name, mime_type, text_value, attachment_id, byte_length)
                 VALUES (?1, 'primary', ?2, NULL, ?3, ?4)",
                params![item_id, input.mime_type, attach_id, bytes.len() as i64],
            )
            .map_err(map_db_err)?;
        }

        // Index active item in FTS5
        let fts_body = if input.is_sensitive {
            String::new()
        } else {
            input
                .text_value
                .clone()
                .unwrap_or_else(|| input.preview_text.clone())
        };
        let source_name = input
            .source_app
            .as_ref()
            .map(|s| s.display_name.as_str())
            .unwrap_or("");
        index_fts_item(
            &tx,
            item_id,
            &input.title,
            &fts_body,
            source_name,
            input.format_kind.as_str(),
        )?;

        tx.commit().map_err(map_db_err)?;
        drop(conn);
        let rev = self.bump_revision();
        Ok((public_id, rev))
    }

    /// Returns a paginated page of clipboard items matching `filter`.
    /// When `trashed` is `true`, lists soft-deleted Trash items; otherwise lists active items.
    /// Uses `LIMIT + 1` over-fetching to determine whether a `next_cursor` exists.
    pub fn list_history(&self, filter: &HistoryFilterDto, trashed: bool) -> CoreResult<HistoryPageDto> {
        let limit = filter.limit.unwrap_or(100).clamp(1, 500);
        let offset = filter
            .cursor
            .as_deref()
            .and_then(|c| c.parse::<usize>().ok())
            .unwrap_or(0);

        let conn = self.conn.lock();
        let (where_sql, mut bind_values) = build_filter_clause(filter, trashed);
        let order_sql = build_order_clause(filter.sort_by.unwrap_or_default(), trashed);

        let count_sql = format!(
            "SELECT COUNT(*) FROM clipboard_items ci
             LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
             WHERE {where_sql}"
        );
        let total_count: i64 = conn
            .query_row(
                &count_sql,
                rusqlite::params_from_iter(bind_values.iter()),
                |row| row.get(0),
            )
            .map_err(map_db_err)?;

        let query_sql = format!(
            "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text, ci.size_bytes,
                    ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                    ci.copy_count, ci.use_count, sa.display_name, ci.is_pinned, ci.is_favorite,
                    ci.is_sensitive, ci.deleted_at
             FROM clipboard_items ci
             LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
             WHERE {where_sql}
             ORDER BY {order_sql}
             LIMIT ? OFFSET ?"
        );
        bind_values.push(SqlValue::Int((limit + 1) as i64));
        bind_values.push(SqlValue::Int(offset as i64));

        let mut stmt = conn.prepare(&query_sql).map_err(map_db_err)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(bind_values.iter()), map_summary_row)
            .map_err(map_db_err)?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(map_db_err)?);
        }

        let has_more = items.len() > limit;
        if has_more {
            items.truncate(limit);
        }
        let next_cursor = if has_more {
            Some((offset + limit).to_string())
        } else {
            None
        };

        Ok(HistoryPageDto {
            items,
            next_cursor,
            total_count,
            revision: self.current_revision(),
        })
    }

    /// Searches active clipboard history using literal (FTS5 with LIKE/GLOB fallback)
    /// or bounded safe regex matching. Empty queries delegate directly to `list_history`.
    pub fn search_items(&self, req: &SearchRequestDto) -> CoreResult<SearchResultDto> {
        let start = Instant::now();
        let query = req.query.trim();
        if query.is_empty() {
            let page = self.list_history(&req.filters, false)?;
            return Ok(SearchResultDto {
                page,
                request_id: req.request_id.clone(),
                elapsed_ms: start.elapsed().as_millis() as u64,
                truncated_scan: false,
            });
        }

        match req.mode {
            SearchMode::Regex => self.search_regex(req, start),
            SearchMode::Literal => self.search_literal(req, start),
        }
    }

    /// Executes a literal search: tries case-insensitive FTS5 first via `search_index_map`,
    /// then falls back to `LIKE` (or `GLOB` when `case_sensitive` is true) for substring hits.
    fn search_literal(&self, req: &SearchRequestDto, start: Instant) -> CoreResult<SearchResultDto> {
        let limit = req.filters.limit.unwrap_or(100).clamp(1, 500);
        let offset = req
            .filters
            .cursor
            .as_deref()
            .and_then(|c| c.parse::<usize>().ok())
            .unwrap_or(0);

        let conn = self.conn.lock();
        let (filter_sql, mut binds) = build_filter_clause(&req.filters, false);
        let order_sql = build_order_clause(req.filters.sort_by.unwrap_or_default(), false);

        // Prefer FTS5 when the query yields valid tokens; fall back to LIKE for substring matches.
        let use_fts = build_fts_query(&req.query).filter(|_| !req.case_sensitive);
        let mut items = Vec::new();
        let mut total_count = 0_i64;

        if let Some(fts_query) = use_fts {
            let mut fts_binds = vec![SqlValue::Text(fts_query)];
            fts_binds.extend(binds.clone());

            let count_sql = format!(
                "SELECT COUNT(*)
                 FROM search_fts
                 JOIN search_index_map sim ON sim.fts_rowid = search_fts.rowid
                 JOIN clipboard_items ci ON ci.id = sim.item_id
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 WHERE search_fts MATCH ? AND {filter_sql}"
            );
            if let Ok(cnt) = conn.query_row(
                &count_sql,
                rusqlite::params_from_iter(fts_binds.iter()),
                |r| r.get::<_, i64>(0),
            ) {
                if cnt > 0 {
                    total_count = cnt;
                    let select_sql = format!(
                        "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text, ci.size_bytes,
                                ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                                ci.copy_count, ci.use_count, sa.display_name, ci.is_pinned, ci.is_favorite,
                                ci.is_sensitive, ci.deleted_at
                         FROM search_fts
                         JOIN search_index_map sim ON sim.fts_rowid = search_fts.rowid
                         JOIN clipboard_items ci ON ci.id = sim.item_id
                         LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                         WHERE search_fts MATCH ? AND {filter_sql}
                         ORDER BY {order_sql}
                         LIMIT ? OFFSET ?"
                    );
                    fts_binds.push(SqlValue::Int((limit + 1) as i64));
                    fts_binds.push(SqlValue::Int(offset as i64));
                    let mut stmt = conn.prepare(&select_sql).map_err(map_db_err)?;
                    let rows = stmt
                        .query_map(rusqlite::params_from_iter(fts_binds.iter()), map_summary_row)
                        .map_err(map_db_err)?;
                    for row in rows {
                        items.push(row.map_err(map_db_err)?);
                    }
                }
            }
        }

        // Exact substring fallback when FTS yields 0 hits or case-sensitive search is requested
        if items.is_empty() && total_count == 0 {
            let escaped = req
                .query
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            let like_pat = format!("%{escaped}%");
            let like_clause = if req.case_sensitive {
                "(ci.title GLOB ? OR ci.preview_text GLOB ? OR COALESCE(ip.text_value, '') GLOB ? OR COALESCE(sa.display_name, '') GLOB ?)"
            } else {
                "(ci.title LIKE ? ESCAPE '\\' OR ci.preview_text LIKE ? ESCAPE '\\' OR COALESCE(ip.text_value, '') LIKE ? ESCAPE '\\' OR COALESCE(sa.display_name, '') LIKE ? ESCAPE '\\')"
            };
            let pat = if req.case_sensitive {
                format!("*{}*", req.query)
            } else {
                like_pat
            };

            let mut sub_binds = vec![
                SqlValue::Text(pat.clone()),
                SqlValue::Text(pat.clone()),
                SqlValue::Text(pat.clone()),
                SqlValue::Text(pat),
            ];
            sub_binds.append(&mut binds);

            let count_sql = format!(
                "SELECT COUNT(*)
                 FROM clipboard_items ci
                 LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 WHERE {like_clause} AND {filter_sql}"
            );
            total_count = conn
                .query_row(
                    &count_sql,
                    rusqlite::params_from_iter(sub_binds.iter()),
                    |r| r.get(0),
                )
                .map_err(map_db_err)?;

            let select_sql = format!(
                "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text, ci.size_bytes,
                        ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                        ci.copy_count, ci.use_count, sa.display_name, ci.is_pinned, ci.is_favorite,
                        ci.is_sensitive, ci.deleted_at
                 FROM clipboard_items ci
                 LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 WHERE {like_clause} AND {filter_sql}
                 ORDER BY {order_sql}
                 LIMIT ? OFFSET ?"
            );
            sub_binds.push(SqlValue::Int((limit + 1) as i64));
            sub_binds.push(SqlValue::Int(offset as i64));

            let mut stmt = conn.prepare(&select_sql).map_err(map_db_err)?;
            let rows = stmt
                .query_map(rusqlite::params_from_iter(sub_binds.iter()), map_summary_row)
                .map_err(map_db_err)?;
            for row in rows {
                items.push(row.map_err(map_db_err)?);
            }
        }

        let has_more = items.len() > limit;
        if has_more {
            items.truncate(limit);
        }

        Ok(SearchResultDto {
            page: HistoryPageDto {
                items,
                next_cursor: if has_more {
                    Some((offset + limit).to_string())
                } else {
                    None
                },
                total_count,
                revision: self.current_revision(),
            },
            request_id: req.request_id.clone(),
            elapsed_ms: start.elapsed().as_millis() as u64,
            truncated_scan: false,
        })
    }

    /// Executes a regex search over up to `MAX_REGEX_SCAN_ITEMS` recent items matching filters.
    /// Sensitive items are matched against title and source app only so body text is never exposed.
    fn search_regex(&self, req: &SearchRequestDto, start: Instant) -> CoreResult<SearchResultDto> {
        let re = compile_safe_regex(&req.query, req.case_sensitive)?;
        let limit = req.filters.limit.unwrap_or(100).clamp(1, 500);
        let offset = req
            .filters
            .cursor
            .as_deref()
            .and_then(|c| c.parse::<usize>().ok())
            .unwrap_or(0);

        let conn = self.conn.lock();
        let (filter_sql, mut binds) = build_filter_clause(&req.filters, false);
        let order_sql = build_order_clause(req.filters.sort_by.unwrap_or_default(), false);
        let scan_limit = (MAX_REGEX_SCAN_ITEMS + 1) as i64;
        binds.push(SqlValue::Int(scan_limit));

        let sql = format!(
            "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text, ci.size_bytes,
                    ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                    ci.copy_count, ci.use_count, sa.display_name, ci.is_pinned, ci.is_favorite,
                    ci.is_sensitive, ci.deleted_at, ip.text_value
             FROM clipboard_items ci
             LEFT JOIN item_payloads ip ON ip.item_id = ci.id
             LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
             WHERE {filter_sql}
             ORDER BY {order_sql}
             LIMIT ?"
        );

        let mut stmt = conn.prepare(&sql).map_err(map_db_err)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(binds.iter()), |row| {
                let summary = map_summary_row(row)?;
                let text_value: Option<String> = row.get(16)?;
                Ok((summary, text_value))
            })
            .map_err(map_db_err)?;

        let mut scanned = 0usize;
        let mut matched: Vec<ClipboardItemSummaryDto> = Vec::new();
        let mut truncated_scan = false;

        for row in rows {
            scanned += 1;
            if scanned > MAX_REGEX_SCAN_ITEMS {
                truncated_scan = true;
                break;
            }
            let (summary, text_value) = row.map_err(map_db_err)?;
            let is_match = if summary.is_sensitive {
                re.is_match(&summary.title)
                    || summary
                        .source_app
                        .as_deref()
                        .map(|s| re.is_match(s))
                        .unwrap_or(false)
            } else {
                re.is_match(&summary.title)
                    || re.is_match(&summary.preview_text)
                    || text_value.as_deref().map(|t| re.is_match(t)).unwrap_or(false)
                    || summary
                        .source_app
                        .as_deref()
                        .map(|s| re.is_match(s))
                        .unwrap_or(false)
            };
            if is_match {
                matched.push(summary);
            }
        }

        let total_count = matched.len() as i64;
        let page_items: Vec<ClipboardItemSummaryDto> =
            matched.into_iter().skip(offset).take(limit).collect();
        let has_more = (offset + page_items.len()) < total_count as usize;

        Ok(SearchResultDto {
            page: HistoryPageDto {
                items: page_items,
                next_cursor: if has_more {
                    Some((offset + limit).to_string())
                } else {
                    None
                },
                total_count,
                revision: self.current_revision(),
            },
            request_id: req.request_id.clone(),
            elapsed_ms: start.elapsed().as_millis() as u64,
            truncated_scan,
        })
    }

    /// Fetches full details for a single clipboard item, including text payload,
    /// decoded image data URL (decrypting `CVE1` attachments if needed), and file paths.
    ///
    /// # Errors
    /// Returns `CoreError::ItemNotFound` if `public_id` does not exist.
    pub fn get_item_detail(&self, public_id: &str) -> CoreResult<ClipboardItemDetailDto> {
        let conn = self.conn.lock();
        let row = conn
            .query_row(
                "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text, ci.size_bytes,
                        ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                        ci.copy_count, ci.use_count, sa.display_name, ci.is_pinned, ci.is_favorite,
                        ci.is_sensitive, ci.deleted_at,
                        ip.mime_type, ip.text_value,
                        a.relative_path, a.width, a.height
                 FROM clipboard_items ci
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                 LEFT JOIN attachments a ON a.id = ip.attachment_id
                 WHERE ci.public_id = ?1",
                [public_id],
                |row| {
                    let summary = map_summary_row(row)?;
                    let mime_type: Option<String> = row.get(16)?;
                    let text_value: Option<String> = row.get(17)?;
                    let rel_path: Option<String> = row.get(18)?;
                    let width: Option<i64> = row.get(19)?;
                    let height: Option<i64> = row.get(20)?;
                    Ok((summary, mime_type, text_value, rel_path, width, height))
                },
            )
            .optional()
            .map_err(map_db_err)?;

        let Some((summary, mime_type, text_value, rel_path, width, height)) = row else {
            return Err(CoreError::ItemNotFound);
        };

        let image_data_url = if let Some(rel) = rel_path {
            if let Ok(bytes) = self.read_attachment_bytes(&rel) {
                let mime = mime_type.as_deref().unwrap_or("image/png");
                Some(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
            } else {
                None
            }
        } else {
            None
        };

        let file_paths = if summary.format_kind == FormatKind::FileRef {
            text_value
                .as_deref()
                .map(|t| {
                    t.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        // For file_ref items pointing to a local image file, provide a safe read-only preview
        // without copying file bytes into the vault (strictly bounded to 15 MB).
        let image_data_url = if image_data_url.is_none() && summary.format_kind == FormatKind::FileRef {
            file_paths.first().and_then(|p| read_image_file_preview(p))
        } else {
            image_data_url
        };

        Ok(ClipboardItemDetailDto {
            summary,
            text_content: text_value,
            mime_type: mime_type.unwrap_or_else(|| "text/plain".to_string()),
            image_data_url,
            image_width: width,
            image_height: height,
            file_paths,
        })
    }

    /// Sets or clears the `is_pinned` flag on an active item and bumps the revision.
    /// Returns `CoreError::ItemNotFound` if the item is missing or trashed.
    pub fn set_pinned(&self, public_id: &str, desired: bool) -> CoreResult<u64> {
        let conn = self.conn.lock();
        let affected = conn
            .execute(
                "UPDATE clipboard_items SET is_pinned = ?1 WHERE public_id = ?2 AND deleted_at IS NULL",
                params![if desired { 1 } else { 0 }, public_id],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err(CoreError::ItemNotFound);
        }
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Sets or clears the `is_favorite` flag on an active item and bumps the revision.
    /// Returns `CoreError::ItemNotFound` if the item is missing or trashed.
    pub fn set_favorite(&self, public_id: &str, desired: bool) -> CoreResult<u64> {
        let conn = self.conn.lock();
        let affected = conn
            .execute(
                "UPDATE clipboard_items SET is_favorite = ?1 WHERE public_id = ?2 AND deleted_at IS NULL",
                params![if desired { 1 } else { 0 }, public_id],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err(CoreError::ItemNotFound);
        }
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Updates `last_used_at` and increments `use_count` when an item is copied or pasted.
    pub fn record_item_used(&self, public_id: &str, now_ms: i64) -> CoreResult<u64> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE clipboard_items SET last_used_at = ?1, use_count = use_count + 1 WHERE public_id = ?2",
            params![now_ms, public_id],
        )
        .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Soft-deletes active items by setting `deleted_at` and removing their FTS5 index map rows
    /// inside a single transaction. Returns `(affected_count, revision)`.
    pub fn move_to_trash(&self, public_ids: &[String], now_ms: i64) -> CoreResult<(usize, u64)> {
        if public_ids.is_empty() {
            return Ok((0, self.current_revision()));
        }
        let mut conn = self.conn.lock();
        // Transaction boundary: mark items trashed and unlink them from search together.
        let tx = conn.transaction().map_err(map_db_err)?;
        let mut affected = 0usize;
        for pid in public_ids {
            let item_id: Option<i64> = tx
                .query_row(
                    "SELECT id FROM clipboard_items WHERE public_id = ?1 AND deleted_at IS NULL",
                    [pid],
                    |r| r.get(0),
                )
                .optional()
                .map_err(map_db_err)?;
            if let Some(id) = item_id {
                tx.execute(
                    "UPDATE clipboard_items SET deleted_at = ?1 WHERE id = ?2",
                    params![now_ms, id],
                )
                .map_err(map_db_err)?;
                remove_fts_item(&tx, id)?;
                affected += 1;
            }
        }
        tx.commit().map_err(map_db_err)?;
        drop(conn);
        let rev = if affected > 0 {
            self.bump_revision()
        } else {
            self.current_revision()
        };
        Ok((affected, rev))
    }

    /// Restores trashed items (`deleted_at = NULL`) and re-indexes them in FTS5 atomically.
    /// Sensitive items are re-indexed with an empty body. Returns `(restored_count, revision)`.
    pub fn restore_from_trash(&self, public_ids: &[String]) -> CoreResult<(usize, u64)> {
        if public_ids.is_empty() {
            return Ok((0, self.current_revision()));
        }
        let mut conn = self.conn.lock();
        // Transaction boundary: restore visibility and rebuild FTS5 mappings together.
        let tx = conn.transaction().map_err(map_db_err)?;
        let mut restored = 0usize;
        for pid in public_ids {
            let row: Option<(i64, String, String, String, String, Option<String>, i64)> = tx
                .query_row(
                    "SELECT ci.id, ci.title, ci.preview_text, ci.format_kind, COALESCE(sa.display_name, ''), ip.text_value, ci.is_sensitive
                     FROM clipboard_items ci
                     LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                     LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                     WHERE ci.public_id = ?1 AND ci.deleted_at IS NOT NULL",
                    [pid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
                )
                .optional()
                .map_err(map_db_err)?;
            if let Some((id, title, preview, format_kind, source_name, text_val, is_sens)) = row {
                tx.execute(
                    "UPDATE clipboard_items SET deleted_at = NULL WHERE id = ?1",
                    [id],
                )
                .map_err(map_db_err)?;
                let body = if is_sens != 0 {
                    String::new()
                } else {
                    text_val.unwrap_or(preview)
                };
                index_fts_item(&tx, id, &title, &body, &source_name, &format_kind)?;
                restored += 1;
            }
        }
        tx.commit().map_err(map_db_err)?;
        drop(conn);
        let rev = if restored > 0 {
            self.bump_revision()
        } else {
            self.current_revision()
        };
        Ok((restored, rev))
    }

    /// Permanently deletes items and any attachment rows no longer referenced by other payloads.
    /// Unreferenced attachment files on disk are deleted only after the transaction commits.
    /// Returns `(removed_count, revision)`.
    pub fn delete_permanently(&self, public_ids: &[String]) -> CoreResult<(usize, u64)> {
        if public_ids.is_empty() {
            return Ok((0, self.current_revision()));
        }
        let mut conn = self.conn.lock();
        // Transaction boundary: delete DB rows and collect orphaned file paths before unlinking on disk.
        let tx = conn.transaction().map_err(map_db_err)?;
        let mut removed = 0usize;
        let mut candidate_paths = Vec::new();

        for pid in public_ids {
            let item_id: Option<i64> = tx
                .query_row(
                    "SELECT id FROM clipboard_items WHERE public_id = ?1",
                    [pid],
                    |r| r.get(0),
                )
                .optional()
                .map_err(map_db_err)?;
            if let Some(id) = item_id {
                remove_fts_item(&tx, id)?;
                let attach_ids: Vec<i64> = {
                    let mut stmt = tx
                        .prepare("SELECT attachment_id FROM item_payloads WHERE item_id = ?1 AND attachment_id IS NOT NULL")
                        .map_err(map_db_err)?;
                    let rows = stmt.query_map([id], |r| r.get::<_, i64>(0)).map_err(map_db_err)?;
                    rows.filter_map(Result::ok).collect()
                };
                tx.execute("DELETE FROM clipboard_items WHERE id = ?1", [id])
                    .map_err(map_db_err)?;
                for aid in attach_ids {
                    let still_used: i64 = tx
                        .query_row(
                            "SELECT COUNT(*) FROM item_payloads WHERE attachment_id = ?1",
                            [aid],
                            |r| r.get(0),
                        )
                        .map_err(map_db_err)?;
                    if still_used == 0 {
                        if let Some(rel) = tx
                            .query_row(
                                "SELECT relative_path FROM attachments WHERE id = ?1",
                                [aid],
                                |r| r.get::<_, String>(0),
                            )
                            .optional()
                            .map_err(map_db_err)?
                        {
                            candidate_paths.push(rel);
                        }
                        tx.execute("DELETE FROM attachments WHERE id = ?1", [aid])
                            .map_err(map_db_err)?;
                    }
                }
                removed += 1;
            }
        }
        tx.commit().map_err(map_db_err)?;
        drop(conn);

        for rel in candidate_paths {
            let _ = fs::remove_file(self.paths.attachments_dir.join(rel));
        }
        let rev = if removed > 0 {
            self.bump_revision()
        } else {
            self.current_revision()
        };
        Ok((removed, rev))
    }

    /// Permanently removes every item currently in Trash. Returns `(removed_count, revision)`.
    pub fn empty_trash(&self) -> CoreResult<(usize, u64)> {
        let ids: Vec<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare("SELECT public_id FROM clipboard_items WHERE deleted_at IS NOT NULL")
                .map_err(map_db_err)?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(map_db_err)?;
            rows.filter_map(Result::ok).collect()
        };
        self.delete_permanently(&ids)
    }

    /// Soft-deletes all active unpinned items by moving them to Trash.
    /// Returns `(affected_count, revision)`.
    pub fn clear_unpinned_history(&self, now_ms: i64) -> CoreResult<(usize, u64)> {
        let ids: Vec<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare("SELECT public_id FROM clipboard_items WHERE deleted_at IS NULL AND is_pinned = 0")
                .map_err(map_db_err)?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(map_db_err)?;
            rows.filter_map(Result::ok).collect()
        };
        self.move_to_trash(&ids, now_ms)
    }

    /// Enforces retention policy in three passes:
    /// 1. Moves unpinned items older than `retention_days` to Trash.
    /// 2. Moves excess unpinned items beyond `max_items` to Trash (newest kept).
    /// 3. Permanently purges Trash items older than `trash_expiry_days`.
    ///
    /// Returns total number of affected items.
    pub fn run_retention_cleanup(&self, settings: &AppSettings, now_ms: i64) -> CoreResult<usize> {
        let age_cutoff = now_ms - (settings.retention_days as i64 * 86_400_000);
        let trash_cutoff = now_ms - (settings.trash_expiry_days as i64 * 86_400_000);

        let expired_active: Vec<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare(
                    "SELECT public_id FROM clipboard_items
                     WHERE deleted_at IS NULL AND is_pinned = 0 AND last_copied_at < ?1",
                )
                .map_err(map_db_err)?;
            let rows = stmt
                .query_map([age_cutoff], |r| r.get::<_, String>(0))
                .map_err(map_db_err)?;
            rows.filter_map(Result::ok).collect()
        };
        let mut affected = 0usize;
        if !expired_active.is_empty() {
            affected += self.move_to_trash(&expired_active, now_ms)?.0;
        }

        let excess_unpinned: Vec<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare(
                    "SELECT public_id FROM clipboard_items
                     WHERE deleted_at IS NULL AND is_pinned = 0
                     ORDER BY last_copied_at DESC, id DESC
                     LIMIT -1 OFFSET ?1",
                )
                .map_err(map_db_err)?;
            let rows = stmt
                .query_map([settings.max_items as i64], |r| r.get::<_, String>(0))
                .map_err(map_db_err)?;
            rows.filter_map(Result::ok).collect()
        };
        if !excess_unpinned.is_empty() {
            affected += self.move_to_trash(&excess_unpinned, now_ms)?.0;
        }

        let expired_trash: Vec<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare(
                    "SELECT public_id FROM clipboard_items
                     WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
                )
                .map_err(map_db_err)?;
            let rows = stmt
                .query_map([trash_cutoff], |r| r.get::<_, String>(0))
                .map_err(map_db_err)?;
            rows.filter_map(Result::ok).collect()
        };
        if !expired_trash.is_empty() {
            affected += self.delete_permanently(&expired_trash)?.0;
        }

        Ok(affected)
    }

    /// Computes database and attachment byte usage plus active/pinned/favorite/trashed counts.
    pub fn storage_usage(&self, settings: &AppSettings) -> CoreResult<StorageUsageDto> {
        let conn = self.conn.lock();
        let active_items: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM clipboard_items WHERE deleted_at IS NULL",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;
        let pinned_items: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM clipboard_items WHERE deleted_at IS NULL AND is_pinned = 1",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;
        let favorite_items: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM clipboard_items WHERE deleted_at IS NULL AND is_favorite = 1",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;
        let trashed_items: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM clipboard_items WHERE deleted_at IS NOT NULL",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;
        let attachments_bytes: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(byte_length), 0) FROM attachments",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;
        drop(conn);

        let database_bytes = fs::metadata(&self.paths.database_file)
            .map(|m| m.len())
            .unwrap_or(0);
        let attachments_bytes = attachments_bytes.max(0) as u64;

        Ok(StorageUsageDto {
            total_bytes: database_bytes + attachments_bytes,
            database_bytes,
            attachments_bytes,
            active_items,
            pinned_items,
            favorite_items,
            trashed_items,
            quota_bytes: settings.quota_mb as u64 * 1024 * 1024,
        })
    }

    /// Aggregates dashboard statistics for active items: totals, time windows (today/7d/30d),
    /// breakdown by format type, top 8 source apps, and 14-day daily capture counts.
    pub fn usage_stats(&self, now_ms: i64) -> CoreResult<crate::contracts::dto::UsageStatsDto> {
        use crate::contracts::dto::{DailyActivityDto, SourceAppStatDto, TypeStatDto, UsageStatsDto};

        const DAY_MS: i64 = 86_400_000;
        let conn = self.conn.lock();

        let (total_items, pinned_items, favorite_items, sensitive_items, total_copies, total_uses): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = conn
            .query_row(
                "SELECT
                    COUNT(*),
                    COALESCE(SUM(CASE WHEN is_pinned = 1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN is_favorite = 1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN is_sensitive = 1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(copy_count), 0),
                    COALESCE(SUM(use_count), 0)
                 FROM clipboard_items
                 WHERE deleted_at IS NULL",
                [],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .map_err(map_db_err)?;

        let attachments_bytes: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(byte_length), 0) FROM attachments",
                [],
                |r| r.get(0),
            )
            .map_err(map_db_err)?;

        let start_of_today = now_ms - (now_ms.rem_euclid(DAY_MS));
        let since_7d = now_ms - 7 * DAY_MS;
        let since_30d = now_ms - 30 * DAY_MS;

        let (captured_today, captured_last_7_days, captured_last_30_days): (i64, i64, i64) = conn
            .query_row(
                "SELECT
                    COALESCE(SUM(CASE WHEN captured_at >= ?1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN captured_at >= ?2 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN captured_at >= ?3 THEN 1 ELSE 0 END), 0)
                 FROM clipboard_items
                 WHERE deleted_at IS NULL",
                params![start_of_today, since_7d, since_30d],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(map_db_err)?;

        let mut type_stmt = conn
            .prepare(
                "SELECT format_kind, COUNT(*) AS cnt
                 FROM clipboard_items
                 WHERE deleted_at IS NULL
                 GROUP BY format_kind
                 ORDER BY cnt DESC, format_kind ASC",
            )
            .map_err(map_db_err)?;
        let by_type: Vec<TypeStatDto> = type_stmt
            .query_map([], |r| {
                let kind: String = r.get(0)?;
                let count: i64 = r.get(1)?;
                Ok(TypeStatDto {
                    format_kind: FormatKind::parse(&kind),
                    count,
                })
            })
            .map_err(map_db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_db_err)?;

        let mut app_stmt = conn
            .prepare(
                "SELECT COALESCE(NULLIF(TRIM(sa.display_name), ''), 'Unknown') AS app_name, COUNT(*) AS cnt
                 FROM clipboard_items ci
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 WHERE ci.deleted_at IS NULL
                 GROUP BY app_name
                 ORDER BY cnt DESC, app_name ASC
                 LIMIT 8",
            )
            .map_err(map_db_err)?;
        let top_apps: Vec<SourceAppStatDto> = app_stmt
            .query_map([], |r| {
                Ok(SourceAppStatDto {
                    app_name: r.get(0)?,
                    count: r.get(1)?,
                })
            })
            .map_err(map_db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_db_err)?;

        let window_start = start_of_today - 13 * DAY_MS;
        let mut day_counts = [0i64; 14];
        let mut day_stmt = conn
            .prepare(
                "SELECT captured_at
                 FROM clipboard_items
                 WHERE deleted_at IS NULL AND captured_at >= ?1",
            )
            .map_err(map_db_err)?;
        let captured_rows = day_stmt
            .query_map([window_start], |r| r.get::<_, i64>(0))
            .map_err(map_db_err)?;
        for ts in captured_rows {
            let ts = ts.map_err(map_db_err)?;
            let idx = (ts - window_start).div_euclid(DAY_MS);
            if (0..14).contains(&idx) {
                day_counts[idx as usize] += 1;
            }
        }
        drop(day_stmt);
        drop(app_stmt);
        drop(type_stmt);
        drop(conn);

        let database_bytes = fs::metadata(&self.paths.database_file)
            .map(|m| m.len())
            .unwrap_or(0);
        let storage_bytes = database_bytes + attachments_bytes.max(0) as u64;

        let daily_activity: Vec<DailyActivityDto> = day_counts
            .iter()
            .enumerate()
            .map(|(i, count)| {
                let offset = (i as i64) - 13;
                let day_label = if offset == 0 {
                    "Today".to_string()
                } else {
                    format!("{offset}d")
                };
                DailyActivityDto {
                    day_label,
                    day_offset: offset,
                    count: *count,
                }
            })
            .collect();

        Ok(UsageStatsDto {
            total_items,
            pinned_items,
            favorite_items,
            sensitive_items,
            total_copies,
            total_uses,
            storage_bytes,
            captured_today,
            captured_last_7_days,
            captured_last_30_days,
            by_type,
            top_apps,
            daily_activity,
        })
    }

    /// Lists all automation rules ordered by ascending priority, then insertion order.
    pub fn list_rules(&self) -> CoreResult<Vec<crate::contracts::dto::AutomationRuleDto>> {
        use crate::contracts::dto::AutomationRuleDto;

        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT public_id, name, enabled, match_format_kind, match_source_app,
                        match_pattern, match_is_regex, action_skip, action_pin, action_favorite,
                        action_tag, action_transform, priority, created_at, updated_at
                 FROM automation_rules
                 ORDER BY priority ASC, id ASC",
            )
            .map_err(map_db_err)?;

        let rows = stmt
            .query_map([], |r| {
                Ok(AutomationRuleDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    enabled: r.get::<_, i64>(2)? != 0,
                    match_format_kind: r.get(3)?,
                    match_source_app: r.get(4)?,
                    match_pattern: r.get(5)?,
                    match_is_regex: r.get::<_, i64>(6)? != 0,
                    action_skip: r.get::<_, i64>(7)? != 0,
                    action_pin: r.get::<_, i64>(8)? != 0,
                    action_favorite: r.get::<_, i64>(9)? != 0,
                    action_tag: r.get(10)?,
                    action_transform: r.get(11)?,
                    priority: r.get(12)?,
                    created_at: r.get(13)?,
                    updated_at: r.get(14)?,
                })
            })
            .map_err(map_db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_db_err)?;

        Ok(rows)
    }

    /// Inserts a new automation rule or updates an existing one by `input.id`.
    /// Validates non-empty name, safe regex syntax, and known transform action names.
    pub fn upsert_rule(
        &self,
        input: &crate::contracts::dto::AutomationRuleInputDto,
        now_ms: i64,
    ) -> CoreResult<(crate::contracts::dto::AutomationRuleDto, u64)> {
        use crate::contracts::dto::AutomationRuleDto;

        let name = input.name.trim();
        if name.is_empty() {
            return Err(CoreError::InvalidInput("Rule name cannot be empty.".into()));
        }

        let clean_opt = |opt: &Option<String>| -> Option<String> {
            opt.as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
        };

        let match_format_kind = clean_opt(&input.match_format_kind);
        let match_source_app = clean_opt(&input.match_source_app);
        let match_pattern = clean_opt(&input.match_pattern);
        let action_tag = clean_opt(&input.action_tag);
        let action_transform = clean_opt(&input.action_transform);

        if input.match_is_regex {
            if let Some(ref pat) = match_pattern {
                compile_safe_regex(pat, false)?;
            }
        }
        if let Some(ref t) = action_transform {
            if crate::core::rules::parse_transform_kind(t).is_none() {
                return Err(CoreError::InvalidInput(format!("Unknown transform: {t}")));
            }
        }

        let conn = self.conn.lock();
        let (public_id, created_at) = if let Some(ref existing_id) = input.id {
            let existing_created: Option<i64> = conn
                .query_row(
                    "SELECT created_at FROM automation_rules WHERE public_id = ?1",
                    [existing_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(map_db_err)?;
            let created = existing_created.ok_or(CoreError::ItemNotFound)?;
            conn.execute(
                "UPDATE automation_rules
                 SET name = ?1, enabled = ?2, match_format_kind = ?3, match_source_app = ?4,
                     match_pattern = ?5, match_is_regex = ?6, action_skip = ?7, action_pin = ?8,
                     action_favorite = ?9, action_tag = ?10, action_transform = ?11,
                     priority = ?12, updated_at = ?13
                 WHERE public_id = ?14",
                params![
                    name,
                    if input.enabled { 1 } else { 0 },
                    match_format_kind,
                    match_source_app,
                    match_pattern,
                    if input.match_is_regex { 1 } else { 0 },
                    if input.action_skip { 1 } else { 0 },
                    if input.action_pin { 1 } else { 0 },
                    if input.action_favorite { 1 } else { 0 },
                    action_tag,
                    action_transform,
                    input.priority,
                    now_ms,
                    existing_id,
                ],
            )
            .map_err(map_db_err)?;
            (existing_id.clone(), created)
        } else {
            let pid = new_public_id();
            conn.execute(
                "INSERT INTO automation_rules (
                    public_id, name, enabled, match_format_kind, match_source_app,
                    match_pattern, match_is_regex, action_skip, action_pin, action_favorite,
                    action_tag, action_transform, priority, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    pid,
                    name,
                    if input.enabled { 1 } else { 0 },
                    match_format_kind,
                    match_source_app,
                    match_pattern,
                    if input.match_is_regex { 1 } else { 0 },
                    if input.action_skip { 1 } else { 0 },
                    if input.action_pin { 1 } else { 0 },
                    if input.action_favorite { 1 } else { 0 },
                    action_tag,
                    action_transform,
                    input.priority,
                    now_ms,
                    now_ms,
                ],
            )
            .map_err(map_db_err)?;
            (pid, now_ms)
        };
        drop(conn);

        let rev = self.bump_revision();
        Ok((
            AutomationRuleDto {
                id: public_id,
                name: name.to_string(),
                enabled: input.enabled,
                match_format_kind,
                match_source_app,
                match_pattern,
                match_is_regex: input.match_is_regex,
                action_skip: input.action_skip,
                action_pin: input.action_pin,
                action_favorite: input.action_favorite,
                action_tag,
                action_transform,
                priority: input.priority,
                created_at,
                updated_at: now_ms,
            },
            rev,
        ))
    }

    /// Enables or disables an automation rule and bumps the revision.
    /// Returns `CoreError::ItemNotFound` if the rule does not exist.
    pub fn toggle_rule(&self, public_id: &str, enabled: bool, now_ms: i64) -> CoreResult<u64> {
        let conn = self.conn.lock();
        let affected = conn
            .execute(
                "UPDATE automation_rules SET enabled = ?1, updated_at = ?2 WHERE public_id = ?3",
                params![if enabled { 1 } else { 0 }, now_ms, public_id],
            )
            .map_err(map_db_err)?;
        drop(conn);
        if affected == 0 {
            return Err(CoreError::ItemNotFound);
        }
        Ok(self.bump_revision())
    }

    /// Deletes an automation rule by its public ID and bumps the revision.
    /// Returns `CoreError::ItemNotFound` if the rule does not exist.
    pub fn delete_rule(&self, public_id: &str) -> CoreResult<u64> {
        let conn = self.conn.lock();
        let affected = conn
            .execute(
                "DELETE FROM automation_rules WHERE public_id = ?1",
                [public_id],
            )
            .map_err(map_db_err)?;
        drop(conn);
        if affected == 0 {
            return Err(CoreError::ItemNotFound);
        }
        Ok(self.bump_revision())
    }

    /// Exports all active clipboard items (with base64-encoded image attachments) and current
    /// settings to a passphrase-encrypted `age` archive (`.cvbak.age`).
    ///
    /// Writes to a temporary `.age.tmp` file before atomically renaming to `destination`.
    ///
    /// # Errors
    /// Returns `CoreError::InvalidInput` if `passphrase` is shorter than 8 characters, or storage/IO errors.
    pub fn export_backup(
        &self,
        destination: &Path,
        passphrase: &str,
        now_ms: i64,
    ) -> CoreResult<BackupSummaryDto> {
        if passphrase.chars().count() < 8 {
            return Err(CoreError::InvalidInput(
                "Backup passphrase must be at least 8 characters.".to_string(),
            ));
        }
        let settings = self.get_settings()?;
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT ci.public_id, ci.format_kind, ci.title, ci.preview_text,
                        COALESCE(ip.mime_type, 'text/plain'), ci.payload_hash, ci.size_bytes,
                        ci.char_count, ci.captured_at, ci.last_copied_at, ci.last_used_at,
                        ci.copy_count, ci.use_count, sa.platform, sa.app_key, sa.display_name,
                        ci.is_pinned, ci.is_favorite, ci.is_sensitive, ip.text_value,
                        a.relative_path, a.width, a.height
                 FROM clipboard_items ci
                 LEFT JOIN item_payloads ip ON ip.item_id = ci.id
                 LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
                 LEFT JOIN attachments a ON a.id = ip.attachment_id
                 WHERE ci.deleted_at IS NULL
                 ORDER BY ci.last_copied_at DESC",
            )
            .map_err(map_db_err)?;

        let rows = stmt
            .query_map([], |row| {
                let rel_path: Option<String> = row.get(20)?;
                let image_base64 = rel_path
                    .and_then(|rel| self.read_attachment_bytes(&rel).ok())
                    .map(|bytes| BASE64.encode(bytes));
                Ok(BackupRecord {
                    public_id: row.get(0)?,
                    format_kind: FormatKind::parse(&row.get::<_, String>(1)?),
                    title: row.get(2)?,
                    preview_text: row.get(3)?,
                    mime_type: row.get(4)?,
                    payload_hash: row.get(5)?,
                    size_bytes: row.get(6)?,
                    char_count: row.get(7)?,
                    captured_at: row.get(8)?,
                    last_copied_at: row.get(9)?,
                    last_used_at: row.get(10)?,
                    copy_count: row.get(11)?,
                    use_count: row.get(12)?,
                    source_platform: row.get(13)?,
                    source_app_key: row.get(14)?,
                    source_display_name: row.get(15)?,
                    is_pinned: row.get::<_, i64>(16)? != 0,
                    is_favorite: row.get::<_, i64>(17)? != 0,
                    is_sensitive: row.get::<_, i64>(18)? != 0,
                    text_value: row.get(19)?,
                    image_base64,
                    image_width: row.get(21)?,
                    image_height: row.get(22)?,
                })
            })
            .map_err(map_db_err)?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(map_db_err)?);
        }
        drop(stmt);
        drop(conn);

        let pinned_count = items.iter().filter(|i| i.is_pinned).count();
        let pkg = BackupPackage {
            format_version: 1,
            schema_version: CURRENT_SCHEMA_VERSION,
            created_at: now_ms,
            encrypted: true,
            settings: Some(settings),
            items,
        };
        let encoded = serde_json::to_vec(&pkg)
            .map_err(|e| CoreError::Storage(format!("Failed to serialize backup: {e}")))?;

        // Stream directly through standard age passphrase encryption to a temp file, then atomically replace.
        use std::io::Write;
        let secret = age::secrecy::SecretString::from(passphrase.to_string());
        let encryptor = age::Encryptor::with_user_passphrase(secret);
        let tmp_path = destination.with_extension("age.tmp");
        let file = fs::File::create(&tmp_path)
            .map_err(|e| CoreError::Storage(format!("Failed to create backup staging file: {e}")))?;
        let mut writer = encryptor
            .wrap_output(file)
            .map_err(|e| CoreError::Storage(format!("Failed to initialize backup encryption: {e}")))?;
        writer
            .write_all(&encoded)
            .map_err(|e| CoreError::Storage(format!("Failed to encrypt backup stream: {e}")))?;
        writer
            .finish()
            .map_err(|e| CoreError::Storage(format!("Failed to finalize encrypted backup: {e}")))?;
        fs::rename(&tmp_path, destination)
            .map_err(|e| CoreError::Storage(format!("Failed to publish encrypted backup: {e}")))?;

        Ok(BackupSummaryDto {
            format_version: pkg.format_version,
            schema_version: pkg.schema_version,
            created_at: pkg.created_at,
            item_count: pkg.items.len(),
            pinned_count,
            includes_settings: true,
            encrypted: true,
        })
    }

    /// Exports active clipboard items to an Excel-compatible UTF-8 (with BOM) CSV file.
    /// Explicitly separated from encrypted `.cvbak.age` backups; omits sensitive items by default.
    pub fn export_csv(&self, destination: &Path, include_sensitive: bool) -> CoreResult<usize> {
        let conn = self.conn.lock();
        let sql = if include_sensitive {
            "SELECT ci.title, ci.format_kind, COALESCE(sa.display_name, ''), ci.last_copied_at,
                    ci.size_bytes, ci.char_count, ci.copy_count, ci.use_count,
                    ci.is_pinned, ci.is_favorite, ci.is_sensitive,
                    COALESCE(ip.text_value, ci.preview_text)
             FROM clipboard_items ci
             LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
             LEFT JOIN item_payloads ip ON ip.item_id = ci.id
             WHERE ci.deleted_at IS NULL
             ORDER BY ci.last_copied_at DESC"
        } else {
            "SELECT ci.title, ci.format_kind, COALESCE(sa.display_name, ''), ci.last_copied_at,
                    ci.size_bytes, ci.char_count, ci.copy_count, ci.use_count,
                    ci.is_pinned, ci.is_favorite, ci.is_sensitive,
                    COALESCE(ip.text_value, ci.preview_text)
             FROM clipboard_items ci
             LEFT JOIN source_apps sa ON sa.id = ci.source_app_id
             LEFT JOIN item_payloads ip ON ip.item_id = ci.id
             WHERE ci.deleted_at IS NULL AND ci.is_sensitive = 0
             ORDER BY ci.last_copied_at DESC"
        };

        let mut stmt = conn.prepare(sql).map_err(map_db_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, i64>(8)? != 0,
                    row.get::<_, i64>(9)? != 0,
                    row.get::<_, String>(11)?,
                ))
            })
            .map_err(map_db_err)?;

        // Stream UTF-8 with a leading BOM (`\u{FEFF}`) so Excel detects UTF-8 automatically.
        let mut csv = String::from("\u{FEFF}Title,Type,Source App,Last Copied (Epoch ms),Size (Bytes),Characters,Copy Count,Use Count,Pinned,Favorite,Content\r\n");
        let mut count = 0usize;
        for row in rows {
            let (title, kind, source, copied_at, size, chars, copies, uses, pinned, fav, content) =
                row.map_err(map_db_err)?;
            let line = [
                csv_escape(&title),
                csv_escape(&kind),
                csv_escape(&source),
                copied_at.to_string(),
                size.to_string(),
                chars.to_string(),
                copies.to_string(),
                uses.to_string(),
                if pinned { "true" } else { "false" }.to_string(),
                if fav { "true" } else { "false" }.to_string(),
                csv_escape(&content),
            ]
            .join(",");
            csv.push_str(&line);
            csv.push_str("\r\n");
            count += 1;
        }
        drop(stmt);
        drop(conn);

        let tmp_path = destination.with_extension("csv.tmp");
        fs::write(&tmp_path, csv.as_bytes())
            .map_err(|e| CoreError::Storage(format!("Failed to stage CSV export: {e}")))?;
        fs::rename(&tmp_path, destination)
            .map_err(|e| CoreError::Storage(format!("Failed to finalize CSV export: {e}")))?;
        Ok(count)
    }

    /// Decrypts and summarizes an encrypted `age` backup archive without importing any records.
    pub fn inspect_backup(
        &self,
        source: &Path,
        passphrase: &str,
    ) -> CoreResult<BackupSummaryDto> {
        let pkg = read_backup_package(source, passphrase)?;
        let pinned_count = pkg.items.iter().filter(|i| i.is_pinned).count();
        Ok(BackupSummaryDto {
            format_version: pkg.format_version,
            schema_version: pkg.schema_version,
            created_at: pkg.created_at,
            item_count: pkg.items.len(),
            pinned_count,
            includes_settings: pkg.settings.is_some(),
            encrypted: true,
        })
    }

    /// Restores items and settings from an encrypted `age` backup archive.
    /// Skips records whose `public_id` already exists in the database or duplicates within the archive.
    pub fn restore_backup(
        &self,
        source: &Path,
        passphrase: &str,
        now_ms: i64,
    ) -> CoreResult<BackupRestoreResultDto> {
        let pkg = read_backup_package(source, passphrase)?;
        let mut seen_ids = HashSet::new();
        let mut restored_items = 0usize;
        let mut skipped_duplicates = 0usize;

        for rec in pkg.items {
            if !seen_ids.insert(rec.public_id.clone()) {
                skipped_duplicates += 1;
                continue;
            }
            let existing: bool = {
                let conn = self.conn.lock();
                conn.query_row(
                    "SELECT COUNT(*) > 0 FROM clipboard_items WHERE public_id = ?1",
                    [&rec.public_id],
                    |r| r.get(0),
                )
                .map_err(map_db_err)?
            };
            if existing {
                skipped_duplicates += 1;
                continue;
            }

            let image_bytes = rec
                .image_base64
                .as_deref()
                .and_then(|b64| BASE64.decode(b64).ok());
            let source_app = match (rec.source_platform, rec.source_app_key, rec.source_display_name) {
                (Some(p), Some(k), Some(d)) => Some(SourceAppInfo {
                    platform: p,
                    app_key: k,
                    display_name: d,
                }),
                _ => None,
            };
            let (title, preview) = if !rec.title.is_empty() {
                (rec.title, rec.preview_text)
            } else if let Some(ref t) = rec.text_value {
                build_title_and_preview(t, 80, 180)
            } else {
                ("Restored item".to_string(), truncate_chars(&rec.mime_type, 80))
            };
            let payload_hash = if !rec.payload_hash.is_empty() {
                rec.payload_hash
            } else if let Some(ref t) = rec.text_value {
                compute_payload_hash(rec.format_kind, t.as_bytes())
            } else if let Some(ref b) = image_bytes {
                compute_payload_hash(rec.format_kind, b)
            } else {
                compute_payload_hash(rec.format_kind, rec.public_id.as_bytes())
            };

            let (new_id, _) = self.insert_capture(InsertCaptureInput {
                format_kind: rec.format_kind,
                title,
                preview_text: preview,
                mime_type: rec.mime_type,
                payload_hash,
                size_bytes: rec.size_bytes.max(0),
                char_count: rec.char_count.max(0),
                is_sensitive: rec.is_sensitive,
                source_app,
                text_value: rec.text_value,
                image_bytes,
                image_width: rec.image_width,
                image_height: rec.image_height,
                keep_duplicates: false,
                now_ms: rec.last_copied_at.max(0),
            })?;
            if rec.is_pinned {
                let _ = self.set_pinned(&new_id, true);
            }
            if rec.is_favorite {
                let _ = self.set_favorite(&new_id, true);
            }
            restored_items += 1;
        }

        if let Some(settings) = pkg.settings {
            let _ = self.update_settings(settings, now_ms);
        }

        Ok(BackupRestoreResultDto {
            restored_items,
            skipped_duplicates,
            revision: self.current_revision(),
        })
    }

    /// Deletes all user data from the database and attachments directory, then resets
    /// `preferences` back to default `AppSettings`.
    pub fn full_reset(&self, now_ms: i64) -> CoreResult<u64> {
        let mut conn = self.conn.lock();
        // Transaction boundary: wipe all tables and reset FTS5 in one atomic unit.
        let tx = conn.transaction().map_err(map_db_err)?;
        tx.execute_batch(
            "DELETE FROM search_index_map;
             -- Contentless FTS5 requires the special 'delete-all' command to purge all indexed tokens.
             INSERT INTO search_fts(search_fts) VALUES('delete-all');
             DELETE FROM item_payloads;
             DELETE FROM clipboard_items;
             DELETE FROM attachments;
             DELETE FROM source_apps;
             DELETE FROM privacy_exclusions;
             DELETE FROM preferences;",
        )
        .map_err(map_db_err)?;
        tx.commit().map_err(map_db_err)?;
        drop(conn);

        if let Ok(entries) = fs::read_dir(&self.paths.attachments_dir) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
        let defaults = AppSettings::default();
        let _ = self.update_settings(defaults, now_ms)?;
        Ok(self.current_revision())
    }

    // -----------------------------------------------------------------------
    // P1: Collections
    // -----------------------------------------------------------------------
    /// Lists all collections along with the count of items assigned to each.
    pub fn list_collections(&self) -> CoreResult<Vec<CollectionDto>> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT c.public_id, c.name, c.color, COUNT(ic.item_id) AS item_count, c.created_at
                 FROM collections c
                 LEFT JOIN item_collections ic ON ic.collection_id = c.id
                 GROUP BY c.id
                 ORDER BY c.name ASC",
            )
            .map_err(map_db_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(CollectionDto {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    item_count: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })
            .map_err(map_db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_db_err)?);
        }
        Ok(out)
    }

    /// Creates a new named collection (1..=80 chars) and bumps the revision.
    pub fn create_collection(
        &self,
        name: &str,
        color: Option<&str>,
        now_ms: i64,
    ) -> CoreResult<(CollectionDto, u64)> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.len() > 80 {
            return Err(CoreError::InvalidInput(
                "Collection name must be between 1 and 80 characters.".to_string(),
            ));
        }
        let public_id = new_public_id();
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO collections (public_id, name, color, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![public_id, trimmed, color, now_ms],
        )
        .map_err(map_db_err)?;
        drop(conn);
        let rev = self.bump_revision();
        Ok((
            CollectionDto {
                id: public_id,
                name: trimmed.to_string(),
                color: color.map(ToOwned::to_owned),
                item_count: 0,
                created_at: now_ms,
            },
            rev,
        ))
    }

    /// Deletes a collection by its public ID and bumps the revision.
    pub fn delete_collection(&self, public_id: &str) -> CoreResult<u64> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM collections WHERE public_id = ?1", [public_id])
            .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Returns the public IDs of collections assigned to a clipboard item.
    pub fn get_item_collections(&self, item_public_id: &str) -> CoreResult<Vec<String>> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT c.public_id
                 FROM collections c
                 JOIN item_collections ic ON ic.collection_id = c.id
                 JOIN clipboard_items ci ON ci.id = ic.item_id
                 WHERE ci.public_id = ?1
                 ORDER BY c.name ASC",
            )
            .map_err(map_db_err)?;
        let rows = stmt
            .query_map([item_public_id], |r| r.get::<_, String>(0))
            .map_err(map_db_err)?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Assigns (`assigned = true`) or removes (`assigned = false`) an item in a collection.
    pub fn set_item_collection(
        &self,
        item_public_id: &str,
        collection_public_id: &str,
        assigned: bool,
    ) -> CoreResult<u64> {
        let conn = self.conn.lock();
        let item_id: i64 = conn
            .query_row(
                "SELECT id FROM clipboard_items WHERE public_id = ?1",
                [item_public_id],
                |r| r.get(0),
            )
            .map_err(|_| CoreError::ItemNotFound)?;
        let col_id: i64 = conn
            .query_row(
                "SELECT id FROM collections WHERE public_id = ?1",
                [collection_public_id],
                |r| r.get(0),
            )
            .map_err(|_| CoreError::ItemNotFound)?;
        if assigned {
            conn.execute(
                "INSERT OR IGNORE INTO item_collections (item_id, collection_id) VALUES (?1, ?2)",
                params![item_id, col_id],
            )
            .map_err(map_db_err)?;
        } else {
            conn.execute(
                "DELETE FROM item_collections WHERE item_id = ?1 AND collection_id = ?2",
                params![item_id, col_id],
            )
            .map_err(map_db_err)?;
        }
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Returns all tag names attached to a clipboard item, sorted alphabetically.
    pub fn get_item_tags(&self, item_public_id: &str) -> CoreResult<Vec<String>> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT t.name
                 FROM tags t
                 JOIN item_tags it ON it.tag_id = t.id
                 JOIN clipboard_items ci ON ci.id = it.item_id
                 WHERE ci.public_id = ?1
                 ORDER BY t.name ASC",
            )
            .map_err(map_db_err)?;
        let rows = stmt
            .query_map([item_public_id], |r| r.get::<_, String>(0))
            .map_err(map_db_err)?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Normalizes a tag to lowercase, ensures it exists in `tags`, and attaches it to an item.
    pub fn add_item_tag(&self, item_public_id: &str, tag_name: &str) -> CoreResult<u64> {
        let clean = tag_name.trim().to_lowercase();
        if clean.is_empty() || clean.len() > 40 {
            return Err(CoreError::InvalidInput(
                "Tag must be between 1 and 40 characters.".to_string(),
            ));
        }
        let conn = self.conn.lock();
        let item_id: i64 = conn
            .query_row(
                "SELECT id FROM clipboard_items WHERE public_id = ?1",
                [item_public_id],
                |r| r.get(0),
            )
            .map_err(|_| CoreError::ItemNotFound)?;
        conn.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", [&clean])
            .map_err(map_db_err)?;
        let tag_id: i64 = conn
            .query_row("SELECT id FROM tags WHERE name = ?1", [&clean], |r| r.get(0))
            .map_err(map_db_err)?;
        conn.execute(
            "INSERT OR IGNORE INTO item_tags (item_id, tag_id) VALUES (?1, ?2)",
            params![item_id, tag_id],
        )
        .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }

    /// Detaches a normalized lowercase tag from a clipboard item and bumps the revision.
    pub fn remove_item_tag(&self, item_public_id: &str, tag_name: &str) -> CoreResult<u64> {
        let clean = tag_name.trim().to_lowercase();
        let conn = self.conn.lock();
        let item_id: i64 = conn
            .query_row(
                "SELECT id FROM clipboard_items WHERE public_id = ?1",
                [item_public_id],
                |r| r.get(0),
            )
            .map_err(|_| CoreError::ItemNotFound)?;
        conn.execute(
            "DELETE FROM item_tags
             WHERE item_id = ?1 AND tag_id IN (SELECT id FROM tags WHERE name = ?2)",
            params![item_id, clean],
        )
        .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }

    // -----------------------------------------------------------------------
    // P1: Editable Snippets
    // -----------------------------------------------------------------------
    /// Lists all reusable snippets ordered by pinned state and most recent update.
    pub fn list_snippets(&self) -> CoreResult<Vec<SnippetDto>> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT public_id, title, body, tags_json, is_pinned, created_at, updated_at
                 FROM snippets
                 ORDER BY is_pinned DESC, updated_at DESC",
            )
            .map_err(map_db_err)?;
        let rows = stmt
            .query_map([], |row| {
                let body: String = row.get(2)?;
                let tags_raw: String = row.get(3)?;
                let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
                let variables = crate::core::snippets::extract_variables(&body);
                Ok(SnippetDto {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    body,
                    tags,
                    variables,
                    is_pinned: row.get::<_, i64>(4)? != 0,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            })
            .map_err(map_db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_db_err)?);
        }
        Ok(out)
    }

    /// Creates a new snippet or updates an existing one by `id`, extracting `{{var}}` placeholders.
    pub fn upsert_snippet(
        &self,
        id: Option<&str>,
        title: &str,
        body: &str,
        tags: &[String],
        is_pinned: bool,
        now_ms: i64,
    ) -> CoreResult<(SnippetDto, u64)> {
        let title = title.trim();
        if title.is_empty() {
            return Err(CoreError::InvalidInput(
                "Snippet title is required.".to_string(),
            ));
        }
        let clean_tags: Vec<String> = tags
            .iter()
            .map(|t| t.trim().to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        let tags_json = serde_json::to_string(&clean_tags).unwrap_or_else(|_| "[]".to_string());
        let variables = crate::core::snippets::extract_variables(body);

        let conn = self.conn.lock();
        let (public_id, created_at) = if let Some(existing_id) = id {
            let created: Option<i64> = conn
                .query_row(
                    "SELECT created_at FROM snippets WHERE public_id = ?1",
                    [existing_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(map_db_err)?;
            if let Some(c) = created {
                conn.execute(
                    "UPDATE snippets
                     SET title = ?1, body = ?2, tags_json = ?3, is_pinned = ?4, updated_at = ?5
                     WHERE public_id = ?6",
                    params![
                        title,
                        body,
                        tags_json,
                        if is_pinned { 1 } else { 0 },
                        now_ms,
                        existing_id
                    ],
                )
                .map_err(map_db_err)?;
                (existing_id.to_string(), c)
            } else {
                return Err(CoreError::ItemNotFound);
            }
        } else {
            let new_id = new_public_id();
            conn.execute(
                "INSERT INTO snippets (public_id, title, body, tags_json, is_pinned, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
                params![
                    new_id,
                    title,
                    body,
                    tags_json,
                    if is_pinned { 1 } else { 0 },
                    now_ms
                ],
            )
            .map_err(map_db_err)?;
            (new_id, now_ms)
        };
        drop(conn);
        let rev = self.bump_revision();
        Ok((
            SnippetDto {
                id: public_id,
                title: title.to_string(),
                body: body.to_string(),
                tags: clean_tags,
                variables,
                is_pinned,
                created_at,
                updated_at: now_ms,
            },
            rev,
        ))
    }

    /// Deletes a snippet by its public ID and bumps the revision.
    pub fn delete_snippet(&self, public_id: &str) -> CoreResult<u64> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM snippets WHERE public_id = ?1", [public_id])
            .map_err(map_db_err)?;
        drop(conn);
        Ok(self.bump_revision())
    }
}

/// Reads, decrypts (via `age` scrypt passphrase identity), and validates a `.cvbak.age`
/// backup archive. Enforces a 256 MB safety cap on both compressed and decompressed sizes.
fn read_backup_package(path: &Path, passphrase: &str) -> CoreResult<BackupPackage> {
    use std::io::Read;
    let meta = fs::metadata(path)
        .map_err(|e| CoreError::InvalidInput(format!("Cannot read backup file: {e}")))?;
    if meta.len() > 256 * 1024 * 1024 {
        return Err(CoreError::InvalidInput(
            "Backup file exceeds the 256 MB safety limit.".to_string(),
        ));
    }
    let encrypted = fs::read(path)
        .map_err(|e| CoreError::Storage(format!("Failed to read backup file: {e}")))?;
    let decryptor = age::Decryptor::new(&encrypted[..])
        .map_err(|_| CoreError::InvalidInput("Backup file is not a valid encrypted age archive.".into()))?;
    let secret = age::secrecy::SecretString::from(passphrase.to_string());
    let reader = decryptor
        .decrypt(std::iter::once(&age::scrypt::Identity::new(secret) as &dyn age::Identity))
        .map_err(|_| {
            CoreError::PermissionRequired("Invalid backup passphrase or corrupted archive.".into())
        })?;
    let mut raw = Vec::new();
    reader
        .take(256 * 1024 * 1024)
        .read_to_end(&mut raw)
        .map_err(|_| CoreError::InvalidInput("Failed to read decrypted backup stream.".into()))?;

    let pkg: BackupPackage = serde_json::from_slice(&raw)
        .map_err(|e| CoreError::InvalidInput(format!("Invalid backup format: {e}")))?;
    if pkg.format_version != 1 {
        return Err(CoreError::InvalidInput(format!(
            "Unsupported backup format version: {}",
            pkg.format_version
        )));
    }
    if pkg.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(CoreError::InvalidInput(
            "Backup was created by a newer version of ClipVault.".to_string(),
        ));
    }
    Ok(pkg)
}

/// Inserts or updates a `source_apps` row and returns its numeric primary key.
fn upsert_source_app(tx: &Connection, src: &SourceAppInfo) -> CoreResult<i64> {
    tx.execute(
        "INSERT INTO source_apps (platform, app_key, display_name)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(platform, app_key) DO UPDATE SET display_name = excluded.display_name",
        params![src.platform, src.app_key, src.display_name],
    )
    .map_err(map_db_err)?;
    tx.query_row(
        "SELECT id FROM source_apps WHERE platform = ?1 AND app_key = ?2",
        params![src.platform, src.app_key],
        |row| row.get(0),
    )
    .map_err(map_db_err)
}

/// Inserts a new row into the contentless `search_fts` table and links it in `search_index_map`.
fn index_fts_item(
    tx: &Connection,
    item_id: i64,
    title: &str,
    body: &str,
    source_name: &str,
    format_kind: &str,
) -> CoreResult<()> {
    remove_fts_item(tx, item_id)?;
    tx.execute(
        "INSERT INTO search_fts (title, body, source_name, format_kind) VALUES (?1, ?2, ?3, ?4)",
        params![title, body, source_name, format_kind],
    )
    .map_err(map_db_err)?;
    let fts_rowid = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO search_index_map (item_id, fts_rowid) VALUES (?1, ?2)",
        params![item_id, fts_rowid],
    )
    .map_err(map_db_err)?;
    Ok(())
}

/// Removes an item's mapping from `search_index_map` so future FTS5 joins skip it.
fn remove_fts_item(tx: &Connection, item_id: i64) -> CoreResult<()> {
    let existing: Option<i64> = tx
        .query_row(
            "SELECT fts_rowid FROM search_index_map WHERE item_id = ?1",
            [item_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(map_db_err)?;
    if let Some(fts_rowid) = existing {
        tx.execute("DELETE FROM search_index_map WHERE item_id = ?1", [item_id])
            .map_err(map_db_err)?;
        // Contentless FTS5 rows cannot be deleted with plain DELETE unless configured with contentless_delete=1;
        // stale rowids are ignored by JOIN search_index_map.
        let _ = fts_rowid;
    }
    Ok(())
}

/// Maps a SQLite summary query row (columns 0..=15) into a `ClipboardItemSummaryDto`.
fn map_summary_row(row: &Row<'_>) -> rusqlite::Result<ClipboardItemSummaryDto> {
    let format_str: String = row.get(1)?;
    Ok(ClipboardItemSummaryDto {
        id: row.get(0)?,
        format_kind: FormatKind::parse(&format_str),
        title: row.get(2)?,
        preview_text: row.get(3)?,
        size_bytes: row.get(4)?,
        char_count: row.get(5)?,
        captured_at: row.get(6)?,
        last_copied_at: row.get(7)?,
        last_used_at: row.get(8)?,
        copy_count: row.get(9)?,
        use_count: row.get(10)?,
        source_app: row.get(11)?,
        is_pinned: row.get::<_, i64>(12)? != 0,
        is_favorite: row.get::<_, i64>(13)? != 0,
        is_sensitive: row.get::<_, i64>(14)? != 0,
        deleted_at: row.get(15)?,
    })
}

/// Dynamically typed bind parameter wrapper for building filtered SQL queries.
#[derive(Debug, Clone)]
enum SqlValue {
    Text(String),
    Int(i64),
}

impl rusqlite::ToSql for SqlValue {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        match self {
            SqlValue::Text(s) => s.to_sql(),
            SqlValue::Int(i) => i.to_sql(),
        }
    }
}

/// Builds a parameterized SQL `WHERE` clause and matching bind values from `HistoryFilterDto`.
fn build_filter_clause(filter: &HistoryFilterDto, trashed: bool) -> (String, Vec<SqlValue>) {
    let mut clauses = Vec::new();
    let mut binds = Vec::new();

    if trashed {
        clauses.push("ci.deleted_at IS NOT NULL".to_string());
    } else {
        clauses.push("ci.deleted_at IS NULL".to_string());
    }

    if filter.pinned_only == Some(true) {
        clauses.push("ci.is_pinned = 1".to_string());
    }
    if filter.favorites_only == Some(true) {
        clauses.push("ci.is_favorite = 1".to_string());
    }
    if let Some(formats) = &filter.format_kinds {
        if !formats.is_empty() {
            let mut format_clauses = Vec::new();
            for fmt in formats {
                if *fmt == FormatKind::Image {
                    format_clauses.push(
                        "(ci.format_kind = 'image' OR (ci.format_kind = 'file_ref' AND (\
                         LOWER(ci.title) LIKE '%.png' OR LOWER(ci.title) LIKE '%.jpg' OR \
                         LOWER(ci.title) LIKE '%.jpeg' OR LOWER(ci.title) LIKE '%.webp' OR \
                         LOWER(ci.title) LIKE '%.gif' OR LOWER(ci.title) LIKE '%.bmp')))"
                            .to_string(),
                    );
                } else {
                    format_clauses.push("ci.format_kind = ?".to_string());
                    binds.push(SqlValue::Text(fmt.as_str().to_string()));
                }
            }
            clauses.push(format!("({})", format_clauses.join(" OR ")));
        }
    }
    if let Some(source) = &filter.source_app {
        if !source.trim().is_empty() {
            clauses.push("sa.display_name = ?".to_string());
            binds.push(SqlValue::Text(source.trim().to_string()));
        }
    }
    if let Some(col_id) = &filter.collection_id {
        if !col_id.trim().is_empty() {
            clauses.push(
                "EXISTS (SELECT 1 FROM item_collections ic JOIN collections c ON c.id = ic.collection_id WHERE ic.item_id = ci.id AND c.public_id = ?)"
                    .to_string(),
            );
            binds.push(SqlValue::Text(col_id.trim().to_string()));
        }
    }
    if let Some(since) = filter.since_ms {
        clauses.push("ci.last_copied_at >= ?".to_string());
        binds.push(SqlValue::Int(since));
    }
    if let Some(until) = filter.until_ms {
        clauses.push("ci.last_copied_at <= ?".to_string());
        binds.push(SqlValue::Int(until));
    }

    (clauses.join(" AND "), binds)
}

/// Maps `SortBy` (or Trash view) to a safe static SQL `ORDER BY` expression.
fn build_order_clause(sort_by: SortBy, trashed: bool) -> &'static str {
    if trashed {
        return "ci.deleted_at DESC, ci.id DESC";
    }
    match sort_by {
        SortBy::Newest => "ci.last_copied_at DESC, ci.id DESC",
        SortBy::Oldest => "ci.last_copied_at ASC, ci.id ASC",
        SortBy::LastUsed => "COALESCE(ci.last_used_at, 0) DESC, ci.last_copied_at DESC, ci.id DESC",
        SortBy::MostUsed => "ci.use_count DESC, ci.copy_count DESC, ci.last_copied_at DESC, ci.id DESC",
    }
}

/// Reads a local image referenced by a `file_ref` item into a base64 data URL preview
/// without copying bytes into ClipVault storage (strictly capped at 15 MB).
fn read_image_file_preview(raw_path: &str) -> Option<String> {
    const MAX_PREVIEW_BYTES: u64 = 15 * 1024 * 1024;
    let path = Path::new(raw_path);
    let ext = path.extension()?.to_str()?.to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        _ => return None,
    };
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_PREVIEW_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    Some(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

/// Escapes a CSV field and neutralizes spreadsheet formula injection (`=`, `+`, `-`, `@`).
fn csv_escape(value: &str) -> String {
    // Prefix spreadsheet formula characters with a single quote so Excel/Sheets treat the cell as text.
    let neutralized = match value.chars().next() {
        Some('=' | '+' | '-' | '@') => format!("'{value}"),
        _ => value.to_string(),
    };
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

/// Converts a `rusqlite::Error` into `CoreError::Storage`.
fn map_db_err(err: rusqlite::Error) -> CoreError {
    CoreError::Storage(format!("Database error: {err}"))
}
