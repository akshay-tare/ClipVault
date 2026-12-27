//! Platform-independent domain core for ClipVault.
//!
//! Contains pure business logic for clipboard classification, deduplication,
//! privacy gating, automation rules, safe search/regex filtering, settings
//! validation, snippet templating, text transformations, and core error types.
//! Nothing in this module depends on Tauri, SQLite, or OS windowing APIs.

/// Clipboard capture models, classification heuristics, and content hashing.
pub mod clipboard;
/// Domain error types and conversion into frontend-safe public errors.
pub mod error;
/// Privacy capture gating and best-effort sensitive-content detection.
pub mod privacy;
/// Priority-ordered automation rule evaluation for captured items.
pub mod rules;
/// ReDoS-safe regular expression compilation and SQLite FTS5 query building.
pub mod search;
/// Application settings model and input validation rules.
pub mod settings;
/// Snippet template placeholder extraction and rendering.
pub mod snippets;
/// Pure, non-destructive clipboard text transformations.
pub mod transformations;
