//! Clipboard domain submodules for ClipVault.
//!
//! Groups payload data models, text format classification helpers, and
//! deterministic BLAKE3 deduplication hashing used when ingesting new copies.

/// Heuristics for classifying text format and generating titles/previews.
pub mod classification;
/// Versioned, format-aware BLAKE3 payload hashing for exact deduplication.
pub mod deduplication;
/// In-memory models representing raw and classified clipboard captures.
pub mod models;
