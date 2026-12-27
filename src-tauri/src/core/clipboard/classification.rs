use crate::contracts::dto::FormatKind;

pub fn classify_text(text: &str) -> FormatKind {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return FormatKind::Text;
    }

    // URL check (single line, http/https)
    if !trimmed.contains('\n')
        && !trimmed.contains(' ')
        && (trimmed.starts_with("https://") || trimmed.starts_with("http://"))
    {
        return FormatKind::Url;
    }

    // Email check (single token with @ and domain dot)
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

fn looks_like_code(trimmed: &str) -> bool {
    let starts_like_json = (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'));
    if starts_like_json && serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        return true;
    }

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

    let has_braces = trimmed.contains('{') && trimmed.contains('}');
    let has_semicolons = trimmed.contains(';');
    if has_braces {
        score += 1;
    }
    if has_semicolons && trimmed.lines().count() >= 2 {
        score += 1;
    }

    score >= 2 || (trimmed.lines().count() == 1 && starts_like_cli(trimmed))
}

fn starts_like_cli(s: &str) -> bool {
    ["npm ", "pnpm ", "yarn ", "cargo ", "git ", "curl ", "docker "]
        .iter()
        .any(|prefix| s.starts_with(prefix))
}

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

pub fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}
