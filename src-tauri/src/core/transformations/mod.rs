use crate::core::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransformKind {
    Trim,
    Uppercase,
    Lowercase,
    TitleCase,
    JsonPretty,
    JsonMinify,
    UrlClean,
    CollapseWhitespace,
}

/// Applies a pure, non-destructive transformation to clipboard text.
/// Never mutates the stored original item.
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
