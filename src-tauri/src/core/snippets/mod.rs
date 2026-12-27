//! Reusable snippet template helpers for ClipVault.
//!
//! Supports simple `{{variable}}` placeholders so users can define reusable
//! text snippets and fill in dynamic fields when pasting.

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Returns the lazily compiled regex matching `{{variable_name}}` placeholders.
///
/// Allows optional inner whitespace and variable names made of ASCII letters,
/// digits, underscores, dots, and hyphens.
fn var_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // Matches `{{ key }}`, capturing `key` in group 1.
    RE.get_or_init(|| Regex::new(r"\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}").expect("valid template regex"))
}

/// Extracts unique `{{variable}}` placeholder names in order of first appearance.
///
/// Duplicate placeholders are deduplicated so the UI prompts for each variable once.
pub fn extract_variables(template: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for cap in var_regex().captures_iter(template) {
        let name = cap[1].to_string();
        if seen.insert(name.clone()) {
            out.push(name);
        }
    }
    out
}

/// Substitutes `{{variable}}` placeholders with provided values.
///
/// Leaves unmatched placeholders intact verbatim (preserving original whitespace).
pub fn render_template(template: &str, values: &HashMap<String, String>) -> String {
    var_regex()
        .replace_all(template, |caps: &regex::Captures<'_>| {
            let key = &caps[1];
            values
                .get(key)
                .cloned()
                .unwrap_or_else(|| caps[0].to_string())
        })
        .into_owned()
}
