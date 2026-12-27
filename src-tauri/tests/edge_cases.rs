use clipvault_lib::contracts::dto::{
    AutomationRuleDto, AutomationRuleInputDto, FormatKind, HistoryFilterDto, PrivacyExclusionDto,
};
use clipvault_lib::core::clipboard::classification::{
    build_title_and_preview, classify_text, truncate_chars,
};
use clipvault_lib::core::clipboard::deduplication::{compute_payload_hash, compute_text_hash};
use clipvault_lib::core::clipboard::models::SourceAppInfo;
use clipvault_lib::core::error::CoreError;
use clipvault_lib::core::privacy::policy::{evaluate_capture_gate, GateDecision};
use clipvault_lib::core::privacy::sensitive_content::looks_like_sensitive_secret;
use clipvault_lib::core::rules::evaluate_rules;
use clipvault_lib::core::settings::models::AppSettings;
use clipvault_lib::core::settings::validation::validate_settings;
use clipvault_lib::core::snippets::{extract_variables, render_template};
use clipvault_lib::core::transformations::{apply_transform, TransformKind};
use clipvault_lib::storage::database::open_database;
use clipvault_lib::storage::paths::AppPaths;
use clipvault_lib::storage::repository::{InsertCaptureInput, Store};
use clipvault_lib::support::clock::SystemClock;
use std::collections::HashMap;
use tempfile::TempDir;

const DAY_MS: i64 = 86_400_000;

fn setup_store() -> (TempDir, Store) {
    let tmp = TempDir::new().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().to_path_buf()).expect("paths");
    let conn = open_database(&paths.database_file, &SystemClock).expect("db");
    (tmp, Store::new(conn, paths))
}

fn insert_text_with_flags(
    store: &Store,
    text: &str,
    now_ms: i64,
    is_sensitive: bool,
    keep_dupes: bool,
) -> String {
    let kind = classify_text(text);
    let (title, preview) = build_title_and_preview(text, 80, 180);
    let (id, _) = store
        .insert_capture(InsertCaptureInput {
            format_kind: kind,
            title,
            preview_text: preview,
            mime_type: "text/plain".to_string(),
            payload_hash: compute_text_hash(kind, text),
            size_bytes: text.len() as i64,
            char_count: text.chars().count() as i64,
            is_sensitive,
            source_app: Some(SourceAppInfo {
                platform: "windows".to_string(),
                app_key: "code.exe".to_string(),
                display_name: "Visual Studio Code".to_string(),
            }),
            text_value: Some(text.to_string()),
            image_bytes: None,
            image_width: None,
            image_height: None,
            keep_duplicates: keep_dupes,
            now_ms,
        })
        .expect("insert");
    id
}

fn make_rule(id: &str, priority: i64) -> AutomationRuleDto {
    AutomationRuleDto {
        id: id.to_string(),
        name: format!("Rule {id}"),
        enabled: true,
        match_format_kind: None,
        match_source_app: None,
        match_pattern: None,
        match_is_regex: false,
        action_skip: false,
        action_pin: false,
        action_favorite: false,
        action_tag: None,
        action_transform: None,
        priority,
        created_at: 0,
        updated_at: 0,
    }
}

// ---------------------------------------------------------------------------
// core::clipboard::{classification, deduplication}
// ---------------------------------------------------------------------------

#[test]
fn clipboard_classification_edge_cases() {
    // Empty and whitespace-only fall back to Text
    assert_eq!(classify_text(""), FormatKind::Text);
    assert_eq!(classify_text("   \t\r\n  "), FormatKind::Text);

    // URLs
    assert_eq!(classify_text("  http://example.com/path  "), FormatKind::Url);
    assert_eq!(
        classify_text("https://example.com/a?b=1#frag"),
        FormatKind::Url
    );
    assert_eq!(
        classify_text("https://example.com with spaces"),
        FormatKind::Text
    );
    assert_eq!(
        classify_text("https://example.com\nhttps://second.example"),
        FormatKind::Text
    );

    // Emails
    assert_eq!(
        classify_text("  user+tag@sub.example.co.uk  "),
        FormatKind::Email
    );
    assert_eq!(classify_text("@example.com"), FormatKind::Text);
    assert_eq!(classify_text("user@"), FormatKind::Text);
    assert_eq!(classify_text("user@localhost"), FormatKind::Text);
    assert_eq!(classify_text("user@.example.com"), FormatKind::Text);
    assert_eq!(classify_text("user@example.com."), FormatKind::Text);
    assert_eq!(classify_text("user@example.com extra"), FormatKind::Text);
    assert_eq!(classify_text("user@example.com\nline2"), FormatKind::Text);

    // Code vs prose
    assert_eq!(classify_text(r#"[{"a":1},{"b":2}]"#), FormatKind::Code);
    assert_eq!(classify_text("npm install react"), FormatKind::Code);
    assert_eq!(classify_text("yarn build"), FormatKind::Code);
    assert_eq!(classify_text("git status"), FormatKind::Code);
    assert_eq!(classify_text("docker ps -a"), FormatKind::Code);
    assert_eq!(classify_text("curl https://example.com"), FormatKind::Code);
    assert_eq!(classify_text("let us meet at noon"), FormatKind::Text);
    assert_eq!(classify_text("日本語のメモです"), FormatKind::Text);
}

#[test]
fn clipboard_title_preview_unicode_and_length_edge_cases() {
    let (empty_title, empty_preview) = build_title_and_preview("", 20, 40);
    assert_eq!(empty_title, "Empty text");
    assert_eq!(empty_preview, "");

    let (ws_title, ws_preview) = build_title_and_preview("   \n\t\n  ", 20, 40);
    assert_eq!(ws_title, "Empty text");
    assert_eq!(ws_preview, "");

    // Leading blank lines skipped; preview joins up to 3 non-empty trimmed lines
    let multi = "\n\n  First line  \n\n  Second line \n  Third line \n  Fourth line  ";
    let (title, preview) = build_title_and_preview(multi, 80, 180);
    assert_eq!(title, "First line");
    assert_eq!(preview, "First line Second line Third line");

    // Multi-byte Unicode truncation by scalar count, ellipsis only when truncated
    let unicode = "日本語🚀éàü";
    assert_eq!(truncate_chars(unicode, 7), "日本語🚀éàü");
    assert_eq!(truncate_chars(unicode, 4), "日本語🚀…");

    let long_title = "α".repeat(50);
    let (truncated_title, _) = build_title_and_preview(&long_title, 10, 100);
    assert_eq!(truncated_title, format!("{}…", "α".repeat(10)));
    assert_eq!(truncated_title.chars().count(), 11);
}

#[test]
fn clipboard_hash_unicode_and_format_domain_separation() {
    // Domain separation across FormatKind
    assert_ne!(
        compute_text_hash(FormatKind::Text, "https://example.com"),
        compute_text_hash(FormatKind::Url, "https://example.com")
    );

    // No Unicode normalization (NFC vs NFD differ)
    assert_ne!(
        compute_text_hash(FormatKind::Text, "caf\u{00E9}"),
        compute_text_hash(FormatKind::Text, "cafe\u{0301}")
    );

    // Whitespace preserved verbatim
    assert_ne!(
        compute_text_hash(FormatKind::Text, "a\nb"),
        compute_text_hash(FormatKind::Text, "a\r\nb")
    );
    assert_ne!(
        compute_text_hash(FormatKind::Text, "item"),
        compute_text_hash(FormatKind::Text, " item")
    );

    // Empty payload is deterministic and matches raw byte helper
    assert_eq!(
        compute_text_hash(FormatKind::Text, ""),
        compute_payload_hash(FormatKind::Text, &[])
    );
}

// ---------------------------------------------------------------------------
// core::transformations
// ---------------------------------------------------------------------------

#[test]
fn transformations_cover_all_eight_variants() {
    assert_eq!(
        apply_transform("  spaced\t ", TransformKind::Trim).unwrap(),
        "spaced"
    );
    assert_eq!(
        apply_transform("café rust", TransformKind::Uppercase).unwrap(),
        "CAFÉ RUST"
    );
    assert_eq!(
        apply_transform("CAFÉ RUST", TransformKind::Lowercase).unwrap(),
        "café rust"
    );
    assert_eq!(
        apply_transform("  hELLO   über  WORLD ", TransformKind::TitleCase).unwrap(),
        "Hello Über World"
    );
    assert_eq!(
        apply_transform(r#"  {"a":1,"b":[2,3]}  "#, TransformKind::JsonPretty).unwrap(),
        "{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}"
    );
    assert_eq!(
        apply_transform("{\n  \"a\": 1,\n  \"b\": 2\n}", TransformKind::JsonMinify).unwrap(),
        r#"{"a":1,"b":2}"#
    );
    assert_eq!(
        apply_transform(
            "https://example.com/item?utm_source=news&keep=1&gclid=xyz#section",
            TransformKind::UrlClean
        )
        .unwrap(),
        "https://example.com/item?keep=1#section"
    );
    assert_eq!(
        apply_transform("a   b\t\tc\n\nd", TransformKind::CollapseWhitespace).unwrap(),
        "a b c d"
    );
}

#[test]
fn transformations_handle_empty_and_invalid_json() {
    for kind in [
        TransformKind::Trim,
        TransformKind::Uppercase,
        TransformKind::Lowercase,
        TransformKind::TitleCase,
        TransformKind::UrlClean,
        TransformKind::CollapseWhitespace,
    ] {
        assert_eq!(apply_transform("", kind).unwrap(), "");
    }

    assert!(matches!(
        apply_transform("", TransformKind::JsonPretty),
        Err(CoreError::InvalidInput(_))
    ));
    assert!(matches!(
        apply_transform("", TransformKind::JsonMinify),
        Err(CoreError::InvalidInput(_))
    ));
    assert!(matches!(
        apply_transform("{not json}", TransformKind::JsonPretty),
        Err(CoreError::InvalidInput(_))
    ));
    assert!(matches!(
        apply_transform("[1, 2,", TransformKind::JsonMinify),
        Err(CoreError::InvalidInput(_))
    ));
}

#[test]
fn transformations_url_clean_edge_cases() {
    // No query string unchanged
    assert_eq!(
        apply_transform("https://example.com/docs", TransformKind::UrlClean).unwrap(),
        "https://example.com/docs"
    );
    assert_eq!(
        apply_transform("https://example.com/docs#intro", TransformKind::UrlClean).unwrap(),
        "https://example.com/docs#intro"
    );

    // Only tracking params removes '?' and preserves fragment
    assert_eq!(
        apply_transform(
            "https://example.com/page?utm_source=a&UTM_MEDIUM=b&fbclid=1&msclkid=2&mc_cid=3&mc_eid=4&ref_src=5&#top",
            TransformKind::UrlClean
        )
        .unwrap(),
        "https://example.com/page#top"
    );

    // Tracking params mixed with real params drops empty pairs too
    assert_eq!(
        apply_transform(
            "https://example.com/search?q=rust&&gclid=abc&page=2&",
            TransformKind::UrlClean
        )
        .unwrap(),
        "https://example.com/search?q=rust&page=2"
    );
}

// ---------------------------------------------------------------------------
// core::snippets
// ---------------------------------------------------------------------------

#[test]
fn snippets_extract_variables_dedup_and_order() {
    assert!(extract_variables("").is_empty());
    assert!(extract_variables("Plain text without vars").is_empty());

    let tmpl = "Hello {{ first_name }}, {{user-id}} {{ first_name }} {{ env.name }} {{user-id}}";
    assert_eq!(
        extract_variables(tmpl),
        vec!["first_name", "user-id", "env.name"]
    );
}

#[test]
fn snippets_render_template_values_missing_and_duplicates() {
    let tmpl = "Hi {{ name }}, your code is {{code}}. Repeat: {{ name }} ({{ missing }}).";
    let mut values = HashMap::new();
    values.insert("name".to_string(), "Maya".to_string());
    values.insert("code".to_string(), "42".to_string());

    assert_eq!(
        render_template(tmpl, &values),
        "Hi Maya, your code is 42. Repeat: Maya ({{ missing }})."
    );

    assert_eq!(render_template(tmpl, &HashMap::new()), tmpl);
    assert_eq!(render_template("", &values), "");
}

// ---------------------------------------------------------------------------
// core::rules
// ---------------------------------------------------------------------------

#[test]
fn rules_priority_order_and_skip_short_circuit() {
    let mut skip_first = make_rule("skip", 1);
    skip_first.action_skip = true;

    let mut pin_second = make_rule("pin", 2);
    pin_second.action_pin = true;
    pin_second.action_favorite = true;
    pin_second.action_tag = Some("later".to_string());
    pin_second.action_transform = Some("uppercase".to_string());

    let outcome = evaluate_rules(&[skip_first, pin_second], FormatKind::Text, None, Some("hi"));
    assert!(outcome.skip);
    assert!(!outcome.pin);
    assert!(!outcome.favorite);
    assert!(outcome.tags.is_empty());
    assert!(outcome.transform.is_none());

    // First matching valid transform wins when rules do not skip
    let mut t1 = make_rule("t1", 10);
    t1.action_transform = Some("trim".to_string());
    let mut t2 = make_rule("t2", 20);
    t2.action_transform = Some("uppercase".to_string());
    let outcome2 = evaluate_rules(&[t1, t2], FormatKind::Text, None, Some(" hi "));
    assert_eq!(outcome2.transform, Some(TransformKind::Trim));
}

#[test]
fn rules_disabled_ignored_and_tags_deduped() {
    let mut disabled_skip = make_rule("disabled", 1);
    disabled_skip.enabled = false;
    disabled_skip.action_skip = true;

    let mut tag_upper = make_rule("tag1", 2);
    tag_upper.action_tag = Some("Work".to_string());

    let mut tag_lower = make_rule("tag2", 3);
    tag_lower.action_tag = Some("  work  ".to_string());

    let mut tag_empty = make_rule("tag3", 4);
    tag_empty.action_tag = Some("   ".to_string());

    let mut tag_other = make_rule("tag4", 5);
    tag_other.action_tag = Some("Urgent".to_string());

    let outcome = evaluate_rules(
        &[disabled_skip, tag_upper, tag_lower, tag_empty, tag_other],
        FormatKind::Text,
        None,
        Some("notes"),
    );
    assert!(!outcome.skip);
    assert_eq!(outcome.tags, vec!["Work", "Urgent"]);
}

#[test]
fn rules_case_insensitive_source_app_and_non_matching() {
    let mut app_rule = make_rule("app", 1);
    app_rule.match_format_kind = Some("url".to_string());
    app_rule.match_source_app = Some("FIREFOX".to_string());
    app_rule.match_pattern = Some("DOCS".to_string());
    app_rule.action_pin = true;

    // Matches case-insensitively
    let matched = evaluate_rules(
        std::slice::from_ref(&app_rule),
        FormatKind::Url,
        Some("Mozilla Firefox Nightly"),
        Some("https://example.com/docs"),
    );
    assert!(matched.pin);

    // Wrong format kind
    let wrong_kind = evaluate_rules(
        std::slice::from_ref(&app_rule),
        FormatKind::Text,
        Some("Mozilla Firefox Nightly"),
        Some("https://example.com/docs"),
    );
    assert!(!wrong_kind.pin);

    // Wrong pattern
    let wrong_pat = evaluate_rules(
        std::slice::from_ref(&app_rule),
        FormatKind::Url,
        Some("Mozilla Firefox Nightly"),
        Some("https://example.com/blog"),
    );
    assert!(!wrong_pat.pin);

    // Pattern against None text payload does not match
    let no_text = evaluate_rules(
        std::slice::from_ref(&app_rule),
        FormatKind::Url,
        Some("Mozilla Firefox Nightly"),
        None,
    );
    assert!(!no_text.pin);

    // Invalid regex rule safely fails to match during evaluation
    let mut bad_regex_rule = make_rule("bad-re", 2);
    bad_regex_rule.match_is_regex = true;
    bad_regex_rule.match_pattern = Some("(unclosed".to_string());
    bad_regex_rule.action_pin = true;
    let bad_re_out = evaluate_rules(&[bad_regex_rule], FormatKind::Text, None, Some("abc"));
    assert!(!bad_re_out.pin);
}

#[test]
fn rules_upsert_rejects_invalid_regex_empty_name_and_unknown_transform() {
    let (_tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;

    let base = AutomationRuleInputDto {
        id: None,
        name: "Valid".to_string(),
        enabled: true,
        match_format_kind: None,
        match_source_app: None,
        match_pattern: None,
        match_is_regex: false,
        action_skip: false,
        action_pin: true,
        action_favorite: false,
        action_tag: None,
        action_transform: None,
        priority: 1,
    };

    // Invalid regex rejected
    let mut invalid_regex = base.clone();
    invalid_regex.match_is_regex = true;
    invalid_regex.match_pattern = Some("[unclosed".to_string());
    assert!(matches!(
        store.upsert_rule(&invalid_regex, now_ms),
        Err(CoreError::InvalidRegex(_))
    ));

    // Empty name rejected
    let mut empty_name = base.clone();
    empty_name.name = "   ".to_string();
    assert!(matches!(
        store.upsert_rule(&empty_name, now_ms),
        Err(CoreError::InvalidInput(_))
    ));

    // Unknown transform rejected
    let mut bad_transform = base;
    bad_transform.action_transform = Some("nonexistent_transform".to_string());
    assert!(matches!(
        store.upsert_rule(&bad_transform, now_ms),
        Err(CoreError::InvalidInput(_))
    ));

    // Missing rule toggle/delete returns ItemNotFound
    assert!(matches!(
        store.toggle_rule("missing-id", false, now_ms),
        Err(CoreError::ItemNotFound)
    ));
    assert!(matches!(
        store.delete_rule("missing-id"),
        Err(CoreError::ItemNotFound)
    ));
}

// ---------------------------------------------------------------------------
// core::privacy::{policy, sensitive_content}
// ---------------------------------------------------------------------------

#[test]
fn privacy_policy_strict_exclusion_and_app_matching() {
    let mut settings = AppSettings::default();
    settings.consent_granted = true;

    let enabled_ex = PrivacyExclusionDto {
        id: 1,
        platform: "windows".to_string(),
        app_key: "1password.exe".to_string(),
        display_name: "1Password".to_string(),
        enabled: true,
    };
    let disabled_ex = PrivacyExclusionDto {
        id: 2,
        platform: "windows".to_string(),
        app_key: "notes.exe".to_string(),
        display_name: "Notes".to_string(),
        enabled: false,
    };
    let exclusions = vec![enabled_ex.clone(), disabled_ex];

    // Confidential flag respected when enabled, allowed when disabled
    settings.ignore_confidential_clipboard = true;
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, true, None, &[]),
        GateDecision::SkipConfidentialFlag
    );
    settings.ignore_confidential_clipboard = false;
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, true, None, &[]),
        GateDecision::Allow
    );

    // Case-insensitive match on app_key and display_name on same platform
    let by_key = SourceAppInfo {
        platform: "windows".to_string(),
        app_key: "1PASSWORD.EXE".to_string(),
        display_name: "Password Vault".to_string(),
    };
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, Some(&by_key), &exclusions),
        GateDecision::SkipExcludedApp
    );
    let by_name = SourceAppInfo {
        platform: "windows".to_string(),
        app_key: "other.exe".to_string(),
        display_name: "1password".to_string(),
    };
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, Some(&by_name), &exclusions),
        GateDecision::SkipExcludedApp
    );

    // Different platform or disabled exclusion allowed
    let other_os = SourceAppInfo {
        platform: "macos".to_string(),
        app_key: "1password.exe".to_string(),
        display_name: "1Password".to_string(),
    };
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, Some(&other_os), &exclusions),
        GateDecision::Allow
    );
    let disabled_src = SourceAppInfo {
        platform: "windows".to_string(),
        app_key: "notes.exe".to_string(),
        display_name: "Notes".to_string(),
    };
    assert_eq!(
        evaluate_capture_gate(
            &settings,
            false,
            false,
            false,
            Some(&disabled_src),
            &exclusions
        ),
        GateDecision::Allow
    );

    // Strict exclusion blocks unknown source ONLY when at least one exclusion is enabled
    settings.strict_exclusion = true;
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, None, &exclusions),
        GateDecision::SkipUnknownSourceStrict
    );
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, None, &[]),
        GateDecision::Allow
    );
    settings.strict_exclusion = false;
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, None, &exclusions),
        GateDecision::Allow
    );
}

#[test]
fn sensitive_content_detects_all_secret_patterns_and_ignores_normal_text() {
    assert!(looks_like_sensitive_secret("-----BEGIN PRIVATE KEY-----"));
    assert!(looks_like_sensitive_secret(
        "-----BEGIN RSA PRIVATE KEY-----"
    ));
    assert!(looks_like_sensitive_secret(
        "-----BEGIN OPENSSH PRIVATE KEY-----"
    ));
    assert!(looks_like_sensitive_secret("AKIAIOSFODNN7EXAMPLE"));
    assert!(looks_like_sensitive_secret(
        "sk-1234567890abcdefghijklmnop"
    ));
    assert!(looks_like_sensitive_secret(
        "ghp_1234567890abcdefghij1234567890"
    ));
    assert!(looks_like_sensitive_secret(
        "github_pat_1234567890abcdefghij"
    ));
    assert!(looks_like_sensitive_secret("xoxb-1234567890-abcdef"));
    assert!(looks_like_sensitive_secret(
        "Authorization: bearer abcdefghijklmnopqrstuvwxyz1234"
    ));

    // Short strings and normal text must not trigger
    assert!(!looks_like_sensitive_secret("sk-short"));
    assert!(!looks_like_sensitive_secret(""));
    assert!(!looks_like_sensitive_secret("Regular meeting notes for Q4"));
    assert!(!looks_like_sensitive_secret(
        "https://docs.example.com/guide"
    ));
    assert!(!looks_like_sensitive_secret("team@example.com"));
}

// ---------------------------------------------------------------------------
// core::settings::validation
// ---------------------------------------------------------------------------

#[test]
fn settings_validation_rejects_invalid_limits_and_enums() {
    let mut s = AppSettings::default();
    assert!(validate_settings(&s).is_ok());

    s.theme = "neon".to_string();
    assert!(validate_settings(&s).is_err());
    s.theme = "light".to_string();

    s.density = "tiny".to_string();
    assert!(validate_settings(&s).is_err());
    s.density = "compact".to_string();

    // retention_days bounds: 1..=3650
    s.retention_days = 0;
    assert!(validate_settings(&s).is_err());
    s.retention_days = 3651;
    assert!(validate_settings(&s).is_err());
    s.retention_days = 1;
    assert!(validate_settings(&s).is_ok());
    s.retention_days = 3650;
    assert!(validate_settings(&s).is_ok());

    // max_items bounds: 10..=500_000
    s.max_items = 9;
    assert!(validate_settings(&s).is_err());
    s.max_items = 500_001;
    assert!(validate_settings(&s).is_err());
    s.max_items = 10;
    assert!(validate_settings(&s).is_ok());

    // quota_mb bounds: 16..=102_400
    s.quota_mb = 15;
    assert!(validate_settings(&s).is_err());
    s.quota_mb = 102_401;
    assert!(validate_settings(&s).is_err());
    s.quota_mb = 16;
    assert!(validate_settings(&s).is_ok());

    // max_text_bytes bounds: 1024..=20MB
    s.max_text_bytes = 1023;
    assert!(validate_settings(&s).is_err());
    s.max_text_bytes = 20 * 1024 * 1024 + 1;
    assert!(validate_settings(&s).is_err());
    s.max_text_bytes = 1024;
    assert!(validate_settings(&s).is_ok());

    // max_image_bytes bounds: 64KB..=100MB
    s.max_image_bytes = 64 * 1024 - 1;
    assert!(validate_settings(&s).is_err());
    s.max_image_bytes = 100 * 1024 * 1024 + 1;
    assert!(validate_settings(&s).is_err());
    s.max_image_bytes = 64 * 1024;
    assert!(validate_settings(&s).is_ok());

    // trash_expiry_days bounds: 1..=365
    s.trash_expiry_days = 0;
    assert!(validate_settings(&s).is_err());
    s.trash_expiry_days = 366;
    assert!(validate_settings(&s).is_err());
    s.trash_expiry_days = 365;
    assert!(validate_settings(&s).is_ok());
}

#[test]
fn settings_validation_rejects_empty_and_case_colliding_shortcuts() {
    let mut s = AppSettings::default();
    s.shortcut_pin_current = "   ".to_string();
    assert!(validate_settings(&s).is_err());

    let mut s2 = AppSettings::default();
    s2.shortcut_toggle_monitoring = format!("  {}  ", s2.shortcut_history.to_lowercase());
    assert!(validate_settings(&s2).is_err());
}

// ---------------------------------------------------------------------------
// storage::repository
// ---------------------------------------------------------------------------

#[test]
fn usage_stats_empty_vault() {
    let (_tmp, store) = setup_store();
    let stats = store.usage_stats(1_700_000_000_000).expect("usage stats");

    assert_eq!(stats.total_items, 0);
    assert_eq!(stats.pinned_items, 0);
    assert_eq!(stats.favorite_items, 0);
    assert_eq!(stats.sensitive_items, 0);
    assert_eq!(stats.total_copies, 0);
    assert_eq!(stats.total_uses, 0);
    assert_eq!(stats.captured_today, 0);
    assert_eq!(stats.captured_last_7_days, 0);
    assert_eq!(stats.captured_last_30_days, 0);
    assert!(stats.by_type.is_empty());
    assert!(stats.top_apps.is_empty());
    assert_eq!(stats.daily_activity.len(), 14);
    assert!(stats.daily_activity.iter().all(|d| d.count == 0));
    assert_eq!(stats.daily_activity[0].day_offset, -13);
    assert_eq!(stats.daily_activity[13].day_offset, 0);
    assert_eq!(stats.daily_activity[13].day_label, "Today");
}

#[test]
fn usage_stats_excludes_trashed_and_checks_14_day_boundaries() {
    let (_tmp, store) = setup_store();
    // Pick an exact UTC day start so boundary offsets are unambiguous
    let start_of_today = 1_700_006_400_000_i64; // divisible by DAY_MS
    let now_ms = start_of_today + 3_600_000; // 01:00 UTC today
    let window_start = start_of_today - 13 * DAY_MS;

    // Exact start of today -> bucket 13 (offset 0)
    insert_text_with_flags(&store, "today item", start_of_today, false, true);
    // Exact start of 14-day window -> bucket 0 (offset -13)
    insert_text_with_flags(&store, "window start item", window_start, false, true);
    // 1 ms before 14-day window -> outside daily_activity, inside last 30 days
    insert_text_with_flags(&store, "before window item", window_start - 1, false, true);

    // Trashed item captured today must be excluded from every metric
    let trashed_id = insert_text_with_flags(&store, "trashed item", now_ms, true, true);
    store.set_pinned(&trashed_id, true).expect("pin trashed");
    store.set_favorite(&trashed_id, true).expect("fav trashed");
    store
        .move_to_trash(&[trashed_id], now_ms + 1000)
        .expect("trash");

    let stats = store.usage_stats(now_ms).expect("usage stats");
    assert_eq!(stats.total_items, 3);
    assert_eq!(stats.pinned_items, 0);
    assert_eq!(stats.favorite_items, 0);
    assert_eq!(stats.sensitive_items, 0);
    assert_eq!(stats.captured_today, 1);
    assert_eq!(stats.captured_last_7_days, 1);
    assert_eq!(stats.captured_last_30_days, 3);
    assert_eq!(stats.daily_activity.len(), 14);
    assert_eq!(stats.daily_activity[0].count, 1);
    assert_eq!(stats.daily_activity[13].count, 1);
    assert_eq!(
        stats.daily_activity.iter().map(|d| d.count).sum::<i64>(),
        2
    );
}

#[test]
fn export_csv_empty_vault_and_omits_sensitive_items() {
    let (tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;

    // Empty vault exports only BOM + header row
    let empty_csv = tmp.path().join("empty.csv");
    assert_eq!(store.export_csv(&empty_csv, false).expect("export empty"), 0);
    let empty_raw = std::fs::read_to_string(&empty_csv).expect("read empty csv");
    assert!(empty_raw.starts_with('\u{FEFF}'));
    assert_eq!(empty_raw.lines().count(), 1);

    // Insert one normal item and one sensitive item
    insert_text_with_flags(&store, "public note", now_ms, false, false);
    insert_text_with_flags(&store, "super-secret-value", now_ms + 1000, true, false);

    // Default export omits sensitive item
    let safe_csv = tmp.path().join("safe.csv");
    assert_eq!(store.export_csv(&safe_csv, false).expect("export safe"), 1);
    let safe_raw = std::fs::read_to_string(&safe_csv).expect("read safe csv");
    assert!(safe_raw.contains("public note"));
    assert!(!safe_raw.contains("super-secret-value"));

    // Explicit include_sensitive includes both
    let full_csv = tmp.path().join("full.csv");
    assert_eq!(store.export_csv(&full_csv, true).expect("export full"), 2);
    let full_raw = std::fs::read_to_string(&full_csv).expect("read full csv");
    assert!(full_raw.contains("public note"));
    assert!(full_raw.contains("super-secret-value"));
}

#[test]
fn collections_create_assign_unassign_delete_and_validation() {
    let (_tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;

    // Name validation
    assert!(matches!(
        store.create_collection("   ", None, now_ms),
        Err(CoreError::InvalidInput(_))
    ));
    assert!(matches!(
        store.create_collection(&"x".repeat(81), None, now_ms),
        Err(CoreError::InvalidInput(_))
    ));

    let item_id = insert_text_with_flags(&store, "collection target", now_ms, false, false);
    let (col, _) = store
        .create_collection("Research", Some("#00AAFF"), now_ms)
        .expect("create");
    assert_eq!(store.list_collections().expect("list")[0].item_count, 0);

    // Assigning missing item or collection fails with ItemNotFound
    assert!(matches!(
        store.set_item_collection("no-such-item", &col.id, true),
        Err(CoreError::ItemNotFound)
    ));
    assert!(matches!(
        store.set_item_collection(&item_id, "no-such-col", true),
        Err(CoreError::ItemNotFound)
    ));

    // Assign then unassign
    store
        .set_item_collection(&item_id, &col.id, true)
        .expect("assign");
    assert_eq!(store.list_collections().expect("list")[0].item_count, 1);
    store
        .set_item_collection(&item_id, &col.id, false)
        .expect("unassign");
    assert_eq!(store.list_collections().expect("list")[0].item_count, 0);
    assert!(store.get_item_collections(&item_id).expect("item cols").is_empty());

    // Re-assign and delete collection; item remains intact
    store
        .set_item_collection(&item_id, &col.id, true)
        .expect("reassign");
    store.delete_collection(&col.id).expect("delete col");
    assert!(store.list_collections().expect("list empty").is_empty());
    assert!(store
        .list_history(&HistoryFilterDto::default(), false)
        .expect("history")
        .items
        .iter()
        .any(|i| i.id == item_id));
}

#[test]
fn backup_rejects_wrong_passphrase_and_short_passphrase() {
    let (tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;
    let backup_path = tmp.path().join("edge.cvbak.age");

    // Passphrase shorter than 8 chars rejected
    assert!(matches!(
        store.export_backup(&backup_path, "short", now_ms),
        Err(CoreError::InvalidInput(_))
    ));

    insert_text_with_flags(&store, "backup payload", now_ms, false, false);
    store
        .export_backup(&backup_path, "correct-horse-battery", now_ms)
        .expect("export");

    assert!(matches!(
        store.inspect_backup(&backup_path, "wrong-passphrase"),
        Err(CoreError::PermissionRequired(_))
    ));
    assert!(matches!(
        store.restore_backup(&backup_path, "wrong-passphrase", now_ms),
        Err(CoreError::PermissionRequired(_))
    ));
}
