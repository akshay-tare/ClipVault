//! Best-effort detection of sensitive credentials and secret tokens.
//!
//! Scans captured text against a lazily compiled set of regexes for common
//! private keys and API token formats. Used to skip or flag likely secrets
//! without ever logging or returning the matched value.

use regex::Regex;
use std::sync::OnceLock;

/// Container holding the compiled secret-detection regular expressions.
struct SecretPatterns {
    /// Compiled patterns tested sequentially against candidate text.
    patterns: Vec<Regex>,
}

/// Returns the process-wide compiled [`SecretPatterns`], initializing them once.
fn compiled_patterns() -> &'static SecretPatterns {
    static PATTERNS: OnceLock<SecretPatterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let raw = [
            // PEM-encoded private key headers (RSA, EC, OpenSSH, DSA, PGP, or generic).
            r"-----BEGIN (?:RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----",
            // AWS long-term access key IDs (AKIA + 16 uppercase alphanumerics).
            r"\bAKIA[0-9A-Z]{16}\b",
            // Common API token prefixes (OpenAI/Stripe-style, GitHub classic/fine-grained, Slack).
            r"\bsk-[A-Za-z0-9_-]{20,}\b",
            r"\bgh[pousr]_[A-Za-z0-9]{20,}\b",
            r"\bgithub_pat_[A-Za-z0-9_]{20,}\b",
            r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b",
            // Case-insensitive HTTP Bearer authorization token header.
            r"(?i)\bBearer\s+[A-Za-z0-9._\-]{24,}\b",
        ];
        // Invalid patterns (none expected) are skipped rather than panicking capture.
        let patterns = raw.iter().filter_map(|p| Regex::new(p).ok()).collect();
        SecretPatterns { patterns }
    })
}

/// Returns `true` if `text` matches any known secret or credential pattern.
///
/// This is a best-effort heuristic; it never logs or returns the matched value.
/// Strings shorter than 12 bytes return `false` immediately as a fast path.
pub fn looks_like_sensitive_secret(text: &str) -> bool {
    // Shortest pattern (Slack xox*-token) is longer than 12 bytes.
    if text.len() < 12 {
        return false;
    }
    compiled_patterns().patterns.iter().any(|re| re.is_match(text))
}
