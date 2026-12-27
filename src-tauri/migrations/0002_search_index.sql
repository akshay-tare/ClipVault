-- 0002_search_index.sql
-- FTS5 full-text search index for active (non-trashed) clipboard items

CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(
    title,
    body,
    source_name,
    format_kind,
    content='',
    tokenize='unicode61'
);

CREATE TABLE IF NOT EXISTS search_index_map (
    item_id INTEGER PRIMARY KEY REFERENCES clipboard_items(id) ON DELETE CASCADE,
    fts_rowid INTEGER NOT NULL UNIQUE
);
