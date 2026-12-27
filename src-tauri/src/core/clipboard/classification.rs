//! Text format classification and display preview generation for ClipVault.
//!
//! Uses fast, non-destructive heuristics to label copied text as URL, Email,
//! Code, or plain Text, and builds truncated titles and previews for the UI
//! without ever mutating the original clipboard content.

use crate::contracts::dto::FormatKind;

/// Classifies raw clipboard text into a [`FormatKind`] using lightweight heuristics.
///
/// Checks in order: empty text (defaults to `Text`), single-token HTTP/HTTPS
/// URL, single-token email address, and code-like content (valid JSON, syntax
/// markers, or CLI command prefix). Falls back to [`FormatKind::Text`].
pub fn classify_text(text: &str) -> FormatKind {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return FormatKind::Text;
    }

    // URL check: single-line token without spaces starting with http:// or https://
    if !trimmed.contains('\n')
        && !trimmed.contains(' ')
        && (trimmed.starts_with("https://") || trimmed.starts_with("http://"))
    {
        return FormatKind::Url;
    }

    // Email check: single token with '@' where neither the local part nor domain is empty,
    // and the domain contains an internal dot (rejecting leading/trailing dots).
    if !trimmed.contains('\n') && !trimmed.contains(' ') && trimmed.contains('@') {
        if let Some((local, domain)) = trimmed.split_once('@') {
            if !local.is_empty()
                && !domain.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
            {
                return FormatKind::Email;
            }
        }
    }

    // Heuristic code detection without modifying original text
    if looks_like_code(trimmed) {
        return FormatKind::Code;
    }

    FormatKind::Text
}

/// Returns `true` when `trimmed` looks like JSON, source code, markup, or a CLI command.
///
/// Valid JSON objects/arrays match immediately. Otherwise a point score is
/// tallied across common language keywords, operators, braces, and multi-line
/// semicolons. A score of at least 2—or a single line starting with a known CLI
/// prefix—classifies the text as code.
fn looks_like_code(trimmed: &str) -> bool {
    let starts_like_json = (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'));
    if starts_like_json && serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        return true;
    }

    // Substring markers spanning Rust, JS/TS, Python, SQL, XML/HTML, and common CLIs.
    let code_markers = [
        "fn ",
        "pub fn ",
        "function ",
        "const ",
        "let ",
        "var ",
        "import ",
        "export ",
        "class ",
        "def ",
        "async ",
        "await ",
        "return ",
        "SELECT ",
        "INSERT ",
        "UPDATE ",
        "DELETE ",
        "CREATE TABLE",
        "=>",
        "===",
        "!==",
        "::",
        "<?xml",
        "<html",
        "<div",
        "npm ",
        "pnpm ",
        "cargo ",
        "git ",
        "curl ",
        "docker ",
    ];

    let mut score = 0;
    for marker in &code_markers {
        if trimmed.contains(marker) {
            score += 1;
        }
    }

    // Structural bonus: matching braces or semicolons across multiple lines.
    let has_braces = trimmed.contains('{') && trimmed.contains('}');
    let has_semicolons = trimmed.contains(';');
    if has_braces {
        score += 1;
    }
    if has_semicolons && trimmed.lines().count() >= 2 {
        score += 1;
    }

    // Threshold of 2 avoids false positives on prose containing one keyword (e.g. "let ").
    score >= 2 || (trimmed.lines().count() == 1 && starts_like_cli(trimmed))
}

/// Returns `true` if a single-line string starts with a recognized developer CLI command.
fn starts_like_cli(s: &str) -> bool {
    ["npm ", "pnpm ", "yarn ", "cargo ", "git ", "curl ", "docker "]
        .iter()
        .any(|prefix| s.starts_with(prefix))
}

/// Builds a `(title, preview)` pair from clipboard text for compact UI display.
///
/// The title is the first non-empty trimmed line truncated to `max_title`
/// Unicode scalar values (falling back to `"Empty text"`). The preview joins
/// up to the first 3 non-empty trimmed lines with spaces and truncates to
/// `max_preview` characters.
pub fn build_title_and_preview(text: &str, max_title: usize, max_preview: usize) -> (String, String) {
    let first_non_empty = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();

    let title = truncate_chars(first_non_empty, max_title);
    let collapsed = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let preview = truncate_chars(&collapsed, max_preview);

    (
        if title.is_empty() {
            "Empty text".to_string()
        } else {
            title
        },
        preview,
    )
}

/// Truncates `input` to at most `max_chars` Unicode characters (`char`s).
///
/// Appends a single ellipsis character (`…`) only when characters were dropped.
/// Using `.chars()` avoids splitting multi-byte UTF-8 sequences.
pub fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}
