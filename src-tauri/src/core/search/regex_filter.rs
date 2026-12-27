use crate::core::error::{CoreError, CoreResult};
use regex::{Regex, RegexBuilder};

pub const MAX_REGEX_PATTERN_LEN: usize = 256;
pub const MAX_REGEX_COMPILED_SIZE: usize = 1_048_576; // 1 MB NFA/DFA limit
pub const MAX_REGEX_SCAN_ITEMS: usize = 25_000;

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

    RegexBuilder::new(pattern)
        .case_insensitive(!case_sensitive)
        .size_limit(MAX_REGEX_COMPILED_SIZE)
        .dfa_size_limit(MAX_REGEX_COMPILED_SIZE)
        .build()
        .map_err(|err| CoreError::InvalidRegex(format!("Invalid regex: {err}")))
}

/// Quotes user literal terms safely for SQLite FTS5 prefix/token queries.
pub fn build_fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| {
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
