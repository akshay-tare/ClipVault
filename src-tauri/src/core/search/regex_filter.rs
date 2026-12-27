//! Safe regex compilation and SQLite FTS5 query building for ClipVault.
//!
//! Enforces pattern-length and compiled-automaton memory limits to prevent
//! pathological regexes from exhausting CPU or RAM, and quotes raw user search
//! terms so special FTS5 operators cannot break search queries.

use crate::core::error::{CoreError, CoreResult};
use regex::{Regex, RegexBuilder};

/// Maximum permitted length (in bytes) of a user-supplied regex pattern.
pub const MAX_REGEX_PATTERN_LEN: usize = 256;
/// Maximum compiled NFA/DFA size in bytes (1 MiB) allowed for a single regex.
pub const MAX_REGEX_COMPILED_SIZE: usize = 1_048_576; // 1 MB NFA/DFA limit
/// Upper bound on clipboard items scanned during an in-memory regex search.
pub const MAX_REGEX_SCAN_ITEMS: usize = 25_000;

/// Compiles a user-supplied regular expression with strict size and length bounds.
///
/// # Errors
/// Returns [`CoreError::InvalidRegex`] if `pattern` is empty, exceeds
/// [`MAX_REGEX_PATTERN_LEN`], has invalid syntax, or exceeds
/// [`MAX_REGEX_COMPILED_SIZE`].
pub fn compile_safe_regex(pattern: &str, case_sensitive: bool) -> CoreResult<Regex> {
    if pattern.is_empty() {
        return Err(CoreError::InvalidRegex(
            "Regular expression cannot be empty.".to_string(),
        ));
    }
    if pattern.len() > MAX_REGEX_PATTERN_LEN {
        return Err(CoreError::InvalidRegex(format!(
            "Regular expression exceeds the {MAX_REGEX_PATTERN_LEN}-character limit."
        )));
    }

    // Rust's `regex` crate guarantees linear-time matching; size limits cap memory use.
    RegexBuilder::new(pattern)
        .case_insensitive(!case_sensitive)
        .size_limit(MAX_REGEX_COMPILED_SIZE)
        .dfa_size_limit(MAX_REGEX_COMPILED_SIZE)
        .build()
        .map_err(|err| CoreError::InvalidRegex(format!("Invalid regex: {err}")))
}

/// Quotes user literal terms safely for SQLite FTS5 prefix/token queries.
///
/// Splits `raw` on whitespace, doubles any embedded `"` characters to escape
/// them inside FTS5 string literals, appends `*` for prefix matching, and joins
/// all terms with `AND`. Returns `None` when `raw` contains no non-empty terms.
pub fn build_fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| {
            // Double quotes escape literal quotes inside an FTS5 quoted token.
            let escaped = t.replace('"', "\"\"");
            format!("\"{escaped}\"*")
        })
        .collect();

    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" AND "))
    }
}
