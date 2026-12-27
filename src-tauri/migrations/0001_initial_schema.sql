-- 0001_initial_schema.sql
-- ClipVault authoritative local SQLite schema (P0)

CREATE TABLE IF NOT EXISTS schema_migrations (
    version     INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    applied_at  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS source_apps (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    platform     TEXT NOT NULL,
    app_key      TEXT NOT NULL,
    display_name TEXT NOT NULL,
    UNIQUE (platform, app_key)
);

CREATE TABLE IF NOT EXISTS attachments (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    public_id      TEXT NOT NULL UNIQUE,
    relative_path  TEXT NOT NULL UNIQUE,
    content_hash   TEXT NOT NULL,
    byte_length    INTEGER NOT NULL CHECK (byte_length >= 0),
    mime_type      TEXT NOT NULL,
    width          INTEGER,
    height         INTEGER,
    created_at     INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS clipboard_items (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    public_id      TEXT NOT NULL UNIQUE,
    format_kind    TEXT NOT NULL CHECK (format_kind IN ('text', 'code', 'url', 'email', 'image', 'file_ref', 'unsupported')),
    title          TEXT NOT NULL,
    preview_text   TEXT NOT NULL,
    payload_hash   TEXT NOT NULL,
    size_bytes     INTEGER NOT NULL CHECK (size_bytes >= 0),
    char_count     INTEGER NOT NULL DEFAULT 0 CHECK (char_count >= 0),
    captured_at    INTEGER NOT NULL,
    last_copied_at INTEGER NOT NULL,
    last_used_at   INTEGER,
    copy_count     INTEGER NOT NULL DEFAULT 1 CHECK (copy_count >= 1),
    use_count      INTEGER NOT NULL DEFAULT 0 CHECK (use_count >= 0),
    source_app_id  INTEGER REFERENCES source_apps(id) ON DELETE SET NULL,
    is_pinned      INTEGER NOT NULL DEFAULT 0 CHECK (is_pinned IN (0, 1)),
    is_favorite    INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    is_sensitive   INTEGER NOT NULL DEFAULT 0 CHECK (is_sensitive IN (0, 1)),
    deleted_at     INTEGER
);

CREATE TABLE IF NOT EXISTS item_payloads (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id       INTEGER NOT NULL REFERENCES clipboard_items(id) ON DELETE CASCADE,
    format_name   TEXT NOT NULL,
    mime_type     TEXT NOT NULL,
    text_value    TEXT,
    attachment_id INTEGER REFERENCES attachments(id) ON DELETE SET NULL,
    byte_length   INTEGER NOT NULL CHECK (byte_length >= 0),
    UNIQUE (item_id, format_name),
    CHECK ((text_value IS NOT NULL AND attachment_id IS NULL) OR (text_value IS NULL AND attachment_id IS NOT NULL))
);

CREATE INDEX IF NOT EXISTS idx_items_active_order
    ON clipboard_items(last_copied_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_items_pinned
    ON clipboard_items(is_pinned, last_copied_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_items_favorite
    ON clipboard_items(is_favorite, last_copied_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_items_format
    ON clipboard_items(format_kind, last_copied_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_items_hash_format
    ON clipboard_items(payload_hash, format_kind)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_items_deleted
    ON clipboard_items(deleted_at DESC, id DESC)
    WHERE deleted_at IS NOT NULL;
