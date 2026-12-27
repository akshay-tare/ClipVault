//! Content deduplication hashing for ClipVault.
//!
//! Produces stable, domain-separated BLAKE3 digests so ClipVault can detect
//! exact duplicate copies without altering whitespace or Unicode normalization.

use crate::contracts::dto::FormatKind;

/// Computes a versioned, format-aware BLAKE3 hex hash over exact payload bytes.
///
/// Includes a version prefix (`cv-v1:`), the [`FormatKind`] string, and the
/// little-endian byte length to prevent cross-format or boundary collisions.
/// Does NOT normalize Unicode or whitespace so exact content identity is preserved.
pub fn compute_payload_hash(format_kind: FormatKind, bytes: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    // Domain-separate hash inputs: version tag, format name, length prefix, raw bytes.
    hasher.update(b"cv-v1:");
    hasher.update(format_kind.as_str().as_bytes());
    hasher.update(b":");
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

/// Convenience wrapper around [`compute_payload_hash`] for UTF-8 text payloads.
pub fn compute_text_hash(format_kind: FormatKind, text: &str) -> String {
    compute_payload_hash(format_kind, text.as_bytes())
}
