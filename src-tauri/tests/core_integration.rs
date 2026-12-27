use clipvault_lib::contracts::dto::{
    FormatKind, HistoryFilterDto, SearchMode, SearchRequestDto,
};
use clipvault_lib::core::clipboard::classification::{build_title_and_preview, classify_text};
use clipvault_lib::core::clipboard::deduplication::compute_text_hash;
use clipvault_lib::core::clipboard::models::SourceAppInfo;
use clipvault_lib::core::privacy::policy::{evaluate_capture_gate, GateDecision};
use clipvault_lib::core::privacy::sensitive_content::looks_like_sensitive_secret;
use clipvault_lib::core::search::regex_filter::compile_safe_regex;
use clipvault_lib::core::settings::models::AppSettings;
use clipvault_lib::core::settings::validation::validate_settings;
use clipvault_lib::storage::database::open_database;
use clipvault_lib::storage::paths::AppPaths;
use clipvault_lib::storage::repository::{InsertCaptureInput, Store};
use clipvault_lib::support::clock::SystemClock;
use tempfile::TempDir;

fn setup_store() -> (TempDir, Store) {
    let tmp = TempDir::new().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().to_path_buf()).expect("paths");
    let conn = open_database(&paths.database_file, &SystemClock).expect("db");
    (tmp, Store::new(conn, paths))
}

fn insert_text(store: &Store, text: &str, now_ms: i64, keep_dupes: bool) -> String {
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
            is_sensitive: false,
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

#[test]
fn classification_identifies_formats() {
    assert_eq!(classify_text("https://example.com/docs"), FormatKind::Url);
    assert_eq!(classify_text("dev@example.com"), FormatKind::Email);
    assert_eq!(
        classify_text("const client = await connect();\nreturn client;"),
        FormatKind::Code
    );
    assert_eq!(classify_text("cargo test --all-targets"), FormatKind::Code);
    assert_eq!(classify_text("{\"env\":\"prod\"}"), FormatKind::Code);
    assert_eq!(classify_text("Meeting notes for Monday"), FormatKind::Text);
}

#[test]
fn hash_preserves_whitespace_and_case() {
    let h1 = compute_text_hash(FormatKind::Text, "hello");
    let h2 = compute_text_hash(FormatKind::Text, "hello ");
    let h3 = compute_text_hash(FormatKind::Text, "Hello");
    assert_ne!(h1, h2);
    assert_ne!(h1, h3);
    assert_eq!(h1, compute_text_hash(FormatKind::Text, "hello"));
}

#[test]
fn sensitive_content_detection_flags_tokens() {
    assert!(looks_like_sensitive_secret(
        "-----BEGIN OPENSSH PRIVATE KEY-----"
    ));
    assert!(looks_like_sensitive_secret("AKIAIOSFODNN7EXAMPLE"));
    assert!(!looks_like_sensitive_secret("normal project meeting notes"));
}

#[test]
fn privacy_gate_blocks_excluded_and_paused() {
    let mut settings = AppSettings::default();
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, None, &[]),
        GateDecision::SkipNoConsent
    );

    settings.consent_granted = true;
    assert_eq!(
        evaluate_capture_gate(&settings, true, false, false, None, &[]),
        GateDecision::SkipPausedOrPrivate
    );
    assert_eq!(
        evaluate_capture_gate(&settings, false, true, false, None, &[]),
        GateDecision::SkipPausedOrPrivate
    );
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, true, None, &[]),
        GateDecision::SkipConfidentialFlag
    );
    assert_eq!(
        evaluate_capture_gate(&settings, false, false, false, None, &[]),
        GateDecision::Allow
    );
}

#[test]
fn settings_validation_rejects_duplicate_shortcuts() {
    let mut settings = AppSettings::default();
    assert!(validate_settings(&settings).is_ok());
    settings.shortcut_history = settings.shortcut_quick_paste.clone();
    assert!(validate_settings(&settings).is_err());
}

#[test]
fn regex_validation_handles_valid_and_invalid() {
    assert!(compile_safe_regex(r"^https://", false).is_ok());
    assert!(compile_safe_regex(r"invoice-[0-9]+", true).is_ok());
    assert!(compile_safe_regex(r"(unclosed", false).is_err());
    assert!(compile_safe_regex("", false).is_err());
}

#[test]
fn store_dedup_search_trash_retention_and_backup() {
    let (tmp, store) = setup_store();
    let t0 = 1_700_000_000_000_i64;

    let id1 = insert_text(&store, "https://docs.example.com/setup", t0, false);
    let id1_dup = insert_text(&store, "https://docs.example.com/setup", t0 + 5_000, false);
    assert_eq!(id1, id1_dup, "exact duplicate should merge");

    let id2 = insert_text(&store, "invoice-2026-0419 pending review", t0 + 10_000, false);
    let detail = store.get_item_detail(&id1).expect("detail");
    assert_eq!(detail.summary.copy_count, 2);

    // Pin id1 so retention spares it
    store.set_pinned(&id1, true).expect("pin");
    store.set_favorite(&id2, true).expect("fav");

    // FTS literal search
    let fts_res = store
        .search_items(&SearchRequestDto {
            query: "invoice".to_string(),
            mode: SearchMode::Literal,
            case_sensitive: false,
            filters: HistoryFilterDto::default(),
            request_id: Some("r1".to_string()),
        })
        .expect("fts search");
    assert_eq!(fts_res.page.items.len(), 1);
    assert_eq!(fts_res.page.items[0].id, id2);

    // Regex search
    let re_res = store
        .search_items(&SearchRequestDto {
            query: r"^https://.*setup$".to_string(),
            mode: SearchMode::Regex,
            case_sensitive: true,
            filters: HistoryFilterDto::default(),
            request_id: Some("r2".to_string()),
        })
        .expect("regex search");
    assert_eq!(re_res.page.items.len(), 1);
    assert_eq!(re_res.page.items[0].id, id1);

    // Retention cleanup: advance 31 days; pinned id1 survives, unpinned id2 moves to trash
    let mut settings = AppSettings::default();
    settings.retention_days = 30;
    let moved = store
        .run_retention_cleanup(&settings, t0 + 31 * 86_400_000)
        .expect("retention");
    assert_eq!(moved, 1);

    let active = store.list_history(&HistoryFilterDto::default(), false).expect("active");
    assert_eq!(active.items.len(), 1);
    assert_eq!(active.items[0].id, id1);

    let trashed = store.list_history(&HistoryFilterDto::default(), true).expect("trashed");
    assert_eq!(trashed.items.len(), 1);
    assert_eq!(trashed.items[0].id, id2);

    // Restore from trash
    store.restore_from_trash(&[id2.clone()]).expect("restore");
    let active_after = store.list_history(&HistoryFilterDto::default(), false).expect("active2");
    assert_eq!(active_after.items.len(), 2);

    // Encrypted age backup export + inspect + wrong passphrase rejection + restore into clean reset store
    let backup_path = tmp.path().join("backup.cvbak.age");
    let pw = "strong-backup-pass-123";
    let summary = store.export_backup(&backup_path, pw, t0).expect("export");
    assert_eq!(summary.item_count, 2);
    assert_eq!(summary.pinned_count, 1);
    assert!(summary.encrypted);

    // Wrong passphrase must fail
    assert!(store.inspect_backup(&backup_path, "wrong-pass").is_err());

    let inspected = store.inspect_backup(&backup_path, pw).expect("inspect");
    assert_eq!(inspected.item_count, 2);
    assert!(inspected.encrypted);

    store.full_reset(t0).expect("reset");
    assert_eq!(
        store.list_history(&HistoryFilterDto::default(), false).expect("empty").items.len(),
        0
    );

    let restored = store.restore_backup(&backup_path, pw, t0).expect("restore backup");
    assert_eq!(restored.restored_items, 2);
    assert_eq!(
        store.list_history(&HistoryFilterDto::default(), false).expect("restored list").items.len(),
        2
    );
}

#[test]
fn store_persists_and_deletes_png_image_attachments() {
    let (tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;
    // Minimal 1x1 valid PNG bytes
    let png_bytes: Vec<u8> = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8,
        6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 0, 1, 0, 0, 5,
        0, 1, 13, 10, 45, 180, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let (id, _) = store
        .insert_capture(InsertCaptureInput {
            format_kind: FormatKind::Image,
            title: "Image (1 × 1)".to_string(),
            preview_text: "PNG image · 1 × 1".to_string(),
            mime_type: "image/png".to_string(),
            payload_hash: "img-hash-1".to_string(),
            size_bytes: png_bytes.len() as i64,
            char_count: 0,
            is_sensitive: false,
            source_app: None,
            text_value: None,
            image_bytes: Some(png_bytes),
            image_width: Some(1),
            image_height: Some(1),
            keep_duplicates: false,
            now_ms,
        })
        .expect("insert image");

    let detail = store.get_item_detail(&id).expect("image detail");
    assert_eq!(detail.summary.format_kind, FormatKind::Image);
    assert!(
        detail
            .image_data_url
            .as_deref()
            .unwrap_or("")
            .starts_with("data:image/png;base64,"),
        "expected base64 PNG data URL"
    );
    assert_eq!(detail.image_width, Some(1));
    assert_eq!(detail.image_height, Some(1));

    // Attachment file should exist on disk before purge and be cleaned up after permanent delete
    let attachments_dir = tmp.path().join("attachments");
    assert_eq!(std::fs::read_dir(&attachments_dir).unwrap().count(), 1);
    store.delete_permanently(&[id]).expect("purge image");
    assert_eq!(std::fs::read_dir(&attachments_dir).unwrap().count(), 0);
}

#[test]
fn p1_collections_snippets_and_transformations() {
    use clipvault_lib::core::snippets::{extract_variables, render_template};
    use clipvault_lib::core::transformations::{apply_transform, TransformKind};
    use std::collections::HashMap;

    let (_tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;

    // Collections CRUD & item assignment/filtering
    let item_id = insert_text(&store, "quarterly report link", now_ms, false);
    let (col, _) = store
        .create_collection("Work", Some("#8878FA"), now_ms)
        .expect("create collection");
    assert_eq!(store.list_collections().expect("list").len(), 1);
    store
        .set_item_collection(&item_id, &col.id, true)
        .expect("assign");
    assert_eq!(
        store.get_item_collections(&item_id).expect("item cols"),
        vec![col.id.clone()]
    );
    let filtered = store
        .list_history(
            &HistoryFilterDto {
                collection_id: Some(col.id.clone()),
                ..HistoryFilterDto::default()
            },
            false,
        )
        .expect("filtered by col");
    assert_eq!(filtered.items.len(), 1);
    assert_eq!(filtered.items[0].id, item_id);

    // Deleting a collection removes association, not the clipboard item
    store.delete_collection(&col.id).expect("delete collection");
    assert_eq!(store.list_collections().expect("list after del").len(), 0);
    assert!(store.get_item_detail(&item_id).is_ok());

    // Item tags CRUD
    store.add_item_tag(&item_id, "Finance").expect("add tag");
    assert_eq!(store.get_item_tags(&item_id).expect("tags"), vec!["finance"]);
    store.remove_item_tag(&item_id, "finance").expect("rm tag");
    assert!(store.get_item_tags(&item_id).expect("tags empty").is_empty());

    // Snippets & template placeholders
    let body = "Hi {{name}}, welcome to {{project}}!";
    assert_eq!(extract_variables(body), vec!["name", "project"]);
    let mut values = HashMap::new();
    values.insert("name".to_string(), "Alex".to_string());
    assert_eq!(
        render_template(body, &values),
        "Hi Alex, welcome to {{project}}!"
    );

    let (snip, _) = store
        .upsert_snippet(None, "Greeting", body, &["work".to_string()], true, now_ms)
        .expect("create snippet");
    assert_eq!(snip.variables, vec!["name", "project"]);
    assert_eq!(store.list_snippets().expect("list snippets").len(), 1);
    store.delete_snippet(&snip.id).expect("delete snippet");
    assert_eq!(store.list_snippets().expect("list after del").len(), 0);

    // Non-destructive transformations
    assert_eq!(
        apply_transform("  hello world  ", TransformKind::Trim).unwrap(),
        "hello world"
    );
    assert_eq!(
        apply_transform("hello world", TransformKind::TitleCase).unwrap(),
        "Hello World"
    );
    assert_eq!(
        apply_transform(r#"{"a":1,"b":2}"#, TransformKind::JsonPretty).unwrap(),
        "{\n  \"a\": 1,\n  \"b\": 2\n}"
    );
    assert_eq!(
        apply_transform(
            "https://example.com/page?utm_source=x&id=42&fbclid=abc#top",
            TransformKind::UrlClean
        )
        .unwrap(),
        "https://example.com/page?id=42#top"
    );
}

#[test]
fn export_csv_writes_utf8_bom_and_neutralizes_formulas() {
    let (tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;
    insert_text(&store, "=SUM(A1:A2)", now_ms, false);
    insert_text(&store, "hello, \"world\"", now_ms + 1000, false);

    let csv_path = tmp.path().join("export.csv");
    let count = store.export_csv(&csv_path, false).expect("export csv");
    assert_eq!(count, 2);

    let raw = std::fs::read_to_string(&csv_path).expect("read csv");
    assert!(raw.starts_with('\u{FEFF}'), "expected UTF-8 BOM for Excel");
    assert!(raw.contains("\"'=SUM(A1:A2)\""), "expected formula neutralization");
    assert!(raw.contains("\"hello, \"\"world\"\"\""), "expected RFC 4180 quoting");
}

#[test]
fn usage_stats_aggregates_counts_types_and_top_apps() {
    let (_tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;
    let id_code = insert_text(&store, "cargo test --all-targets", now_ms, false);
    insert_text(&store, "https://example.com/docs", now_ms - 86_400_000, false);
    insert_text(&store, "Meeting notes for Monday", now_ms - 10 * 86_400_000, false);
    store.set_pinned(&id_code, true).expect("pin");
    store.set_favorite(&id_code, true).expect("favorite");
    store.record_item_used(&id_code, now_ms + 1000).expect("use");

    let stats = store.usage_stats(now_ms + 2000).expect("usage stats");
    assert_eq!(stats.total_items, 3);
    assert_eq!(stats.pinned_items, 1);
    assert_eq!(stats.favorite_items, 1);
    assert_eq!(stats.total_uses, 1);
    assert_eq!(stats.captured_today, 1);
    assert_eq!(stats.captured_last_7_days, 2);
    assert_eq!(stats.captured_last_30_days, 3);
    assert_eq!(stats.daily_activity.len(), 14);
    assert_eq!(stats.by_type.len(), 3);
    assert_eq!(stats.top_apps.len(), 1);
    assert_eq!(stats.top_apps[0].app_name, "Visual Studio Code");
    assert_eq!(stats.top_apps[0].count, 3);
}

#[test]
fn automation_rules_crud_and_evaluation() {
    use clipvault_lib::contracts::dto::AutomationRuleInputDto;
    use clipvault_lib::core::rules::evaluate_rules;
    use clipvault_lib::core::transformations::TransformKind;

    let (_tmp, store) = setup_store();
    let now_ms = 1_700_000_000_000_i64;

    let (clean_rule, _) = store
        .upsert_rule(
            &AutomationRuleInputDto {
                id: None,
                name: "Clean UTM links".to_string(),
                enabled: true,
                match_format_kind: Some("url".to_string()),
                match_source_app: None,
                match_pattern: Some("utm_".to_string()),
                match_is_regex: false,
                action_skip: false,
                action_pin: true,
                action_favorite: false,
                action_tag: Some("clean-link".to_string()),
                action_transform: Some("url_clean".to_string()),
                priority: 10,
            },
            now_ms,
        )
        .expect("create clean rule");

    store
        .upsert_rule(
            &AutomationRuleInputDto {
                id: None,
                name: "Skip noise".to_string(),
                enabled: true,
                match_format_kind: Some("text".to_string()),
                match_source_app: Some("NoiseApp".to_string()),
                match_pattern: Some("^temp:".to_string()),
                match_is_regex: true,
                action_skip: true,
                action_pin: false,
                action_favorite: false,
                action_tag: None,
                action_transform: None,
                priority: 20,
            },
            now_ms,
        )
        .expect("create skip rule");

    let rules = store.list_rules().expect("list rules");
    assert_eq!(rules.len(), 2);

    let url_outcome = evaluate_rules(
        &rules,
        FormatKind::Url,
        Some("Browser"),
        Some("https://example.com?utm_source=x&id=1"),
    );
    assert!(!url_outcome.skip);
    assert!(url_outcome.pin);
    assert_eq!(url_outcome.tags, vec!["clean-link".to_string()]);
    assert_eq!(url_outcome.transform, Some(TransformKind::UrlClean));

    let skip_outcome = evaluate_rules(
        &rules,
        FormatKind::Text,
        Some("My NoiseApp Window"),
        Some("temp: scratch value"),
    );
    assert!(skip_outcome.skip);

    store.toggle_rule(&clean_rule.id, false, now_ms + 1).expect("toggle off");
    let rules_after = store.list_rules().expect("list rules after toggle");
    let disabled_outcome = evaluate_rules(
        &rules_after,
        FormatKind::Url,
        Some("Browser"),
        Some("https://example.com?utm_source=x"),
    );
    assert!(!disabled_outcome.pin);
    assert!(disabled_outcome.transform.is_none());

    store.delete_rule(&clean_rule.id).expect("delete rule");
    assert_eq!(store.list_rules().expect("list").len(), 1);
}
