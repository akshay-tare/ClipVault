CREATE TABLE IF NOT EXISTS automation_rules (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    public_id          TEXT NOT NULL UNIQUE,
    name               TEXT NOT NULL,
    enabled            INTEGER NOT NULL DEFAULT 1,
    match_format_kind  TEXT,
    match_source_app   TEXT,
    match_pattern      TEXT,
    match_is_regex     INTEGER NOT NULL DEFAULT 0,
    action_skip        INTEGER NOT NULL DEFAULT 0,
    action_pin         INTEGER NOT NULL DEFAULT 0,
    action_favorite    INTEGER NOT NULL DEFAULT 0,
    action_tag         TEXT,
    action_transform   TEXT,
    priority           INTEGER NOT NULL DEFAULT 100,
    created_at         INTEGER NOT NULL,
    updated_at         INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_automation_rules_enabled_priority
    ON automation_rules (enabled, priority ASC, id ASC);
