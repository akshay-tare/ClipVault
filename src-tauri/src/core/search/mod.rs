//! Search and query-safety utilities for ClipVault.
//!
//! Provides bounded regular expression compilation and safe SQLite FTS5 query
//! escaping used by both interactive search and automation rule matching.

/// Safe regex compilation limits and FTS5 literal query construction.
pub mod regex_filter;
