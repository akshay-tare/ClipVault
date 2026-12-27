use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

fn var_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}").expect("valid template regex"))
}

/// Extracts unique `{{variable}}` placeholder names in order of first appearance.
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
/// Leaves unmatched placeholders intact.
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
