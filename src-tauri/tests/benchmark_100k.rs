use clipvault_lib::contracts::dto::{
    FormatKind, HistoryFilterDto, SearchMode, SearchRequestDto,
};
use clipvault_lib::storage::database::open_database;
use clipvault_lib::storage::paths::AppPaths;
use clipvault_lib::storage::repository::Store;
use clipvault_lib::support::clock::SystemClock;
use rusqlite::params;
use std::time::Instant;
use tempfile::TempDir;

#[test]
fn benchmark_100k_items_search_latency() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().to_path_buf()).expect("paths");
    let conn = open_database(&paths.database_file, &SystemClock).expect("db");

    // Seed 100,000 synthetic text entries inside a single transaction for speed
    let seed_start = Instant::now();
    let base_ms = 1_700_000_000_000_i64;
    let tx = conn.unchecked_transaction().expect("tx");
    {
        let mut ins_item = tx
            .prepare_cached(
                "INSERT INTO clipboard_items (
                    public_id, format_kind, title, preview_text, payload_hash,
                    size_bytes, char_count, captured_at, last_copied_at,
                    copy_count, use_count, is_pinned, is_favorite, is_sensitive
                ) VALUES (?1, 'text', ?2, ?3, ?4, ?5, ?5, ?6, ?6, 1, 0, 0, 0, 0)",
            )
            .expect("ins_item");
        let mut ins_payload = tx
            .prepare_cached(
                "INSERT INTO item_payloads (item_id, format_name, mime_type, text_value, byte_length)
                 VALUES (?1, 'primary', 'text/plain', ?2, ?3)",
            )
            .expect("ins_payload");
        let mut ins_fts = tx
            .prepare_cached(
                "INSERT INTO search_fts (title, body, source_name, format_kind)
                 VALUES (?1, ?2, 'BenchApp', 'text')",
            )
            .expect("ins_fts");
        let mut ins_map = tx
            .prepare_cached("INSERT INTO search_index_map (item_id, fts_rowid) VALUES (?1, ?2)")
            .expect("ins_map");

        for i in 0..100_000_i64 {
            let pid = format!("bench-{i}");
            let body = if i == 75_432 {
                "needle_clipvault_invoice_2026_special benchmark target".to_string()
            } else {
                format!("Synthetic clipboard entry number {i} for local history performance testing")
            };
            let ts = base_ms + i * 1000;
            ins_item
                .execute(params![pid, body, body, format!("h-{i}"), body.len() as i64, ts])
                .expect("item");
            let item_id = tx.last_insert_rowid();
            ins_payload
                .execute(params![item_id, body, body.len() as i64])
                .expect("payload");
            ins_fts.execute(params![body, body]).expect("fts");
            let fts_rowid = tx.last_insert_rowid();
            ins_map.execute(params![item_id, fts_rowid]).expect("map");
        }
    }
    tx.commit().expect("commit");
    let seed_ms = seed_start.elapsed().as_millis();

    let store = Store::new(conn, paths);

    // Measure 20 warm FTS5 literal queries
    let mut fts_latencies = Vec::new();
    for _ in 0..20 {
        let t = Instant::now();
        let res = store
            .search_items(&SearchRequestDto {
                query: "needle_clipvault_invoice_2026_special".to_string(),
                mode: SearchMode::Literal,
                case_sensitive: false,
                filters: HistoryFilterDto {
                    limit: Some(50),
                    ..Default::default()
                },
                request_id: None,
            })
            .expect("fts search");
        assert_eq!(res.page.items.len(), 1);
        fts_latencies.push(t.elapsed().as_micros() as f64 / 1000.0);
    }
    fts_latencies.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let fts_p95 = fts_latencies[18];

    // Measure 5 bounded regex scans
    let mut regex_latencies = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        let res = store
            .search_items(&SearchRequestDto {
                query: r"invoice_[0-9]+".to_string(),
                mode: SearchMode::Regex,
                case_sensitive: false,
                filters: HistoryFilterDto {
                    format_kinds: Some(vec![FormatKind::Text]),
                    limit: Some(50),
                    ..Default::default()
                },
                request_id: None,
            })
            .expect("regex search");
        assert_eq!(res.page.items.len(), 1);
        assert!(res.truncated_scan);
        regex_latencies.push(t.elapsed().as_micros() as f64 / 1000.0);
    }
    regex_latencies.sort_by(|a, b| a.partial_cmp(b).unwrap());

    // Measure paginated list fetch (top 100 newest)
    let t_list = Instant::now();
    let page = store
        .list_history(
            &HistoryFilterDto {
                limit: Some(100),
                ..Default::default()
            },
            false,
        )
        .expect("list");
    let list_ms = t_list.elapsed().as_micros() as f64 / 1000.0;
    assert_eq!(page.items.len(), 100);
    assert_eq!(page.total_count, 100_000);

    println!(
        "100K BENCHMARK RESULTS: seed={}ms | list_top100={:.2}ms | fts_literal_p95={:.2}ms (target <=50ms) | regex_25k_scan_p50={:.2}ms",
        seed_ms, list_ms, fts_p95, regex_latencies[2]
    );
}
