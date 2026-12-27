//! Storage layer for ClipVault.
//!
//! Organizes SQLite/SQLCipher database initialization (`database`), OS data
//! directory layout (`paths`), envelope and key encryption (`encryption`),
//! and the serialized repository/backup API (`repository`).

/// SQLite/SQLCipher connection setup, pragma configuration, and schema migrations.
pub mod database;
/// Key management, vault bootstrap manifest, and AEAD envelope encryption helpers.
pub mod encryption;
/// Platform-appropriate filesystem paths for the database, attachments, logs, and temp files.
pub mod paths;
/// Thread-safe `Store` wrapping the single SQLite writer connection, search, and backups.
pub mod repository;
