//! Backup module placeholder.
//!
//! Encrypted `age` backup export, inspection, restore, and CSV export live
//! directly on `Store` in `storage::repository` so that all reads and writes
//! stay serialized behind the single SQLite writer mutex.

// Backup/export/restore implementation lives directly in repository.rs
// to stay serialized with the single SQLite writer connection.
