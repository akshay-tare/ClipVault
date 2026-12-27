//! Automation rule engine for ClipVault.
//!
//! Evaluates user-defined [`AutomationRuleDto`] entries in priority order
//! against each classified clipboard capture to determine whether to skip,
//! pin, favorite, tag, or transform the item.

use crate::contracts::dto::{AutomationRuleDto, FormatKind};
use crate::core::search::regex_filter::compile_safe_regex;
use crate::core::transformations::TransformKind;

/// Combined actions produced by evaluating all matching automation rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleOutcome {
    /// If `true`, the item should be discarded without storing it.
    pub skip: bool,
    /// If `true`, the stored item should be pinned automatically.
    pub pin: bool,
    /// If `true`, the stored item should be marked as a favorite.
    pub favorite: bool,
    /// Deduplicated tag names (case-insensitive) to attach to the item.
    pub tags: Vec<String>,
    /// First matching text transformation to apply (subsequent rules do not overwrite it).
    pub transform: Option<TransformKind>,
}

/// Parses a snake_case transformation identifier stored on a rule into a [`TransformKind`].
///
/// Returns `None` if `raw` does not match any supported transformation name.
pub fn parse_transform_kind(raw: &str) -> Option<TransformKind> {
    match raw.trim() {
        "trim" => Some(TransformKind::Trim),
        "uppercase" => Some(TransformKind::Uppercase),
        "lowercase" => Some(TransformKind::Lowercase),
        "title_case" => Some(TransformKind::TitleCase),
        "json_pretty" => Some(TransformKind::JsonPretty),
        "json_minify" => Some(TransformKind::JsonMinify),
        "url_clean" => Some(TransformKind::UrlClean),
        "collapse_whitespace" => Some(TransformKind::CollapseWhitespace),
        _ => None,
    }
}

/// Evaluates enabled automation rules in priority order against a captured clipboard item.
///
/// Rules are expected to be pre-sorted by priority. The first matching rule
/// with `action_skip` short-circuits and returns immediately. Pin, favorite,
/// and unique tags accumulate across matching rules; only the first matching
/// valid `action_transform` is kept.
pub fn evaluate_rules(
    rules: &[AutomationRuleDto],
    format_kind: FormatKind,
    source_app: Option<&str>,
    text_value: Option<&str>,
) -> RuleOutcome {
    let mut outcome = RuleOutcome::default();

    for rule in rules {
        if !rule.enabled {
            continue;
        }
        if !rule_matches(rule, format_kind, source_app, text_value) {
            continue;
        }

        // Skip takes absolute precedence over all other actions.
        if rule.action_skip {
            outcome.skip = true;
            return outcome;
        }
        if rule.action_pin {
            outcome.pin = true;
        }
        if rule.action_favorite {
            outcome.favorite = true;
        }
        if let Some(ref tag) = rule.action_tag {
            let cleaned = tag.trim();
            // Avoid duplicate tags differing only by ASCII case.
            if !cleaned.is_empty() && !outcome.tags.iter().any(|t| t.eq_ignore_ascii_case(cleaned))
            {
                outcome.tags.push(cleaned.to_string());
            }
        }
        // Only the highest-priority matching rule chooses the transform.
        if outcome.transform.is_none() {
            if let Some(ref t) = rule.action_transform {
                outcome.transform = parse_transform_kind(t);
            }
        }
    }

    outcome
}

/// Checks whether a single rule's configured match criteria all succeed.
///
/// Empty/unset criteria are treated as wildcards. Regex patterns are compiled
/// via [`compile_safe_regex`] (case-insensitive) and invalid regexes cause the
/// rule not to match.
fn rule_matches(
    rule: &AutomationRuleDto,
    format_kind: FormatKind,
    source_app: Option<&str>,
    text_value: Option<&str>,
) -> bool {
    if let Some(ref expected) = rule.match_format_kind {
        if !expected.trim().is_empty() && FormatKind::parse(expected.trim()) != format_kind {
            return false;
        }
    }

    if let Some(ref expected_app) = rule.match_source_app {
        let needle = expected_app.trim().to_lowercase();
        if !needle.is_empty() {
            let actual = source_app.unwrap_or("").to_lowercase();
            if !actual.contains(&needle) {
                return false;
            }
        }
    }

    if let Some(ref pattern) = rule.match_pattern {
        let pat = pattern.trim();
        if !pat.is_empty() {
            // Non-text payloads cannot match a text pattern.
            let Some(hay) = text_value else {
                return false;
            };
            if rule.match_is_regex {
                match compile_safe_regex(pat, false) {
                    Ok(re) => {
                        if !re.is_match(hay) {
                            return false;
                        }
                    }
                    Err(_) => return false,
                }
            } else if !hay.to_lowercase().contains(&pat.to_lowercase()) {
                return false;
            }
        }
    }

    true
}
