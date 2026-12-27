//! Pure, non-destructive clipboard text transformations for ClipVault.
//!
//! Transformations produce a new formatted string without mutating the stored
//! original clipboard item. Invoked both by user quick-actions and by the
//! automation rule engine.

use crate::core::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};

/// Supported text transformation operations, serialized as `snake_case`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransformKind {
    /// Removes leading and trailing whitespace.
    Trim,
    /// Converts all characters to uppercase (Unicode-aware).
    Uppercase,
    /// Converts all characters to lowercase (Unicode-aware).
    Lowercase,
    /// Capitalizes the first character of each whitespace-separated word.
    TitleCase,
    /// Pretty-prints valid JSON with standard indentation.
    JsonPretty,
    /// Compacts valid JSON onto a single line without unnecessary whitespace.
    JsonMinify,
    /// Strips common tracking query parameters (e.g., `utm_*`, `fbclid`, `gclid`).
    UrlClean,
    /// Replaces runs of whitespace (including newlines) with single spaces.
    CollapseWhitespace,
}

/// Applies a pure, non-destructive transformation to clipboard text.
///
/// Never mutates the stored original item.
///
/// # Errors
/// Returns [`CoreError::InvalidInput`] for [`TransformKind::JsonPretty`] or
/// [`TransformKind::JsonMinify`] if `input` is not valid JSON.
pub fn apply_transform(input: &str, kind: TransformKind) -> CoreResult<String> {
    match kind {
        TransformKind::Trim => Ok(input.trim().to_string()),
        TransformKind::Uppercase => Ok(input.to_uppercase()),
        TransformKind::Lowercase => Ok(input.to_lowercase()),
        TransformKind::TitleCase => Ok(input
            .split_whitespace()
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        // Uppercase only the first Unicode scalar; lowercase the remainder.
                        format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" ")),
        TransformKind::CollapseWhitespace => {
            Ok(input.split_whitespace().collect::<Vec<_>>().join(" "))
        }
        TransformKind::JsonPretty => {
            let val: serde_json::Value = serde_json::from_str(input.trim())
                .map_err(|e| CoreError::InvalidInput(format!("Input is not valid JSON: {e}")))?;
            serde_json::to_string_pretty(&val)
                .map_err(|e| CoreError::InvalidInput(format!("Failed to format JSON: {e}")))
        }
        TransformKind::JsonMinify => {
            let val: serde_json::Value = serde_json::from_str(input.trim())
                .map_err(|e| CoreError::InvalidInput(format!("Input is not valid JSON: {e}")))?;
            serde_json::to_string(&val)
                .map_err(|e| CoreError::InvalidInput(format!("Failed to minify JSON: {e}")))
        }
        TransformKind::UrlClean => Ok(clean_tracking_params(input.trim())),
    }
}

/// Removes known analytics and ad-tracking parameters from a URL query string.
///
/// Preserves the base URL, non-tracking query parameters, and any `#fragment`.
/// Strings without a `?` query separator are returned unchanged.
fn clean_tracking_params(raw: &str) -> String {
    let Some((base, query_and_hash)) = raw.split_once('?') else {
        return raw.to_string();
    };
    let (query, fragment) = match query_and_hash.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (query_and_hash, None),
    };

    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            // Compare parameter keys case-insensitively and drop empty pairs (e.g. trailing '&').
            let key = pair.split('=').next().unwrap_or("").to_lowercase();
            !key.is_empty()
                && !key.starts_with("utm_")
                && !matches!(
                    key.as_str(),
                    "fbclid" | "gclid" | "msclkid" | "mc_cid" | "mc_eid" | "ref_src"
                )
        })
        .collect();

    let mut out = if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    };
    if let Some(frag) = fragment {
        out.push('#');
        out.push_str(frag);
    }
    out
}
