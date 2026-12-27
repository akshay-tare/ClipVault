use regex::Regex;
use std::sync::OnceLock;

struct SecretPatterns {
    patterns: Vec<Regex>,
}

fn compiled_patterns() -> &'static SecretPatterns {
    static PATTERNS: OnceLock<SecretPatterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let raw = [
            // Private key blocks
            r"-----BEGIN (?:RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----",
            // AWS access key ID
            r"\bAKIA[0-9A-Z]{16}\b",
            // Common API token prefixes
            r"\bsk-[A-Za-z0-9_-]{20,}\b",
            r"\bgh[pousr]_[A-Za-z0-9]{20,}\b",
            r"\bgithub_pat_[A-Za-z0-9_]{20,}\b",
            r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b",
            // Bearer token header
            r"(?i)\bBearer\s+[A-Za-z0-9._\-]{24,}\b",
        ];
        let patterns = raw.iter().filter_map(|p| Regex::new(p).ok()).collect();
        SecretPatterns { patterns }
    })
}

/// Best-effort sensitive-content detection.
/// Never logs or returns the matched secret value.
pub fn looks_like_sensitive_secret(text: &str) -> bool {
    if text.len() < 12 {
        return false;
    }
    compiled_patterns().patterns.iter().any(|re| re.is_match(text))
}
