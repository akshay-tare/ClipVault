use crate::contracts::dto::FormatKind;

/// Computes a versioned, format-aware BLAKE3 hash over exact payload bytes.
/// Does NOT normalize Unicode or whitespace so exact content identity is preserved.
pub fn compute_payload_hash(format_kind: FormatKind, bytes: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"cv-v1:");
    hasher.update(format_kind.as_str().as_bytes());
    hasher.update(b":");
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

pub fn compute_text_hash(format_kind: FormatKind, text: &str) -> String {
    compute_payload_hash(format_kind, text.as_bytes())
}
