//! Database connection management and schema migrations for ClipVault.
//!
//! Opens plaintext or SQLCipher-encrypted SQLite databases, applies runtime
//! durability and concurrency pragmas, and runs embedded SQL migrations in
//! version order inside transactions.

use crate::core::error::{CoreError, CoreResult};
use crate::support::clock::Clock;
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

/// Ordered list of embedded SQL migrations: `(version, name, sql)`.
/// Migrations are compiled directly into the binary with `include_str!`.
const MIGRATIONS: &[(i64, &str, &str)] = &[
    (
        1,
        "0001_initial_schema",
        include_str!("../../migrations/0001_initial_schema.sql"),
    ),
    (
        2,
        "0002_search_index",
        include_str!("../../migrations/0002_search_index.sql"),
    ),
    (
        3,
        "0003_preferences",
        include_str!("../../migrations/0003_preferences.sql"),
    ),
    (
        4,
        "0004_p1_organization",
        include_str!("../../migrations/0004_p1_organization.sql"),
    ),
    (
        5,
        "0005_automation_rules",
        include_str!("../../migrations/0005_automation_rules.sql"),
    ),
];

/// Latest schema version understood by this build of ClipVault.
/// Stored in backups and checked against `schema_migrations` on startup.
pub const CURRENT_SCHEMA_VERSION: u32 = 5;

/// Opens a plaintext SQLite database at `path`, configures pragmas, and runs
/// any pending schema migrations.
///
/// # Errors
/// Returns `CoreError::Storage` if opening, configuring, or migrating fails, or
/// if the database schema is newer than `CURRENT_SCHEMA_VERSION`.
pub fn open_database(path: &Path, clock: &dyn Clock) -> CoreResult<Connection> {
    let conn = Connection::open(path)
        .map_err(|e| CoreError::Storage(format!("Failed to open database: {e}")))?;
    configure_connection(&conn)?;
    run_migrations(&conn, clock)?;
    Ok(conn)
}

/// Opens a SQLCipher-encrypted database using a derived 256-bit raw key.
/// Fails closed if SQLCipher is not linked or if the key is wrong.
///
/// # Errors
/// - `CoreError::Storage` if opening fails or SQLCipher is unavailable.
/// - `CoreError::PermissionRequired` if applying or verifying `db_key` fails.
pub fn open_encrypted_database(
    path: &Path,
    db_key: &[u8; 32],
    clock: &dyn Clock,
) -> CoreResult<Connection> {
    let conn = Connection::open(path)
        .map_err(|e| CoreError::Storage(format!("Failed to open encrypted database: {e}")))?;

    // Check that the linked SQLite build actually includes SQLCipher; never
    // silently fall back to opening an unencrypted database.
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version;", [], |row| row.get(0))
        .ok();
    if cipher_version.as_deref().unwrap_or("").is_empty() {
        return Err(CoreError::Storage(
            "SQLCipher is unavailable; refusing plaintext fallback.".to_string(),
        ));
    }

    // Pass the 32-byte key as raw hex (`x'...'`) so SQLCipher skips its own
    // PBKDF2 derivation (ClipVault already derived the key via Argon2/KDF).
    let hex_key: String = db_key.iter().map(|b| format!("{b:02x}")).collect();
    conn.execute_batch(&format!("PRAGMA key = \"x'{hex_key}'\";"))
        .map_err(|_| CoreError::PermissionRequired("Failed to apply database key.".into()))?;

    // Keep temp tables/sorts in memory so decrypted scratch pages do not leak
    // to disk, then force a read of `sqlite_master` to verify the key works
    // before running any schema mutation.
    conn.execute_batch("PRAGMA temp_store = MEMORY;")
        .map_err(|_| CoreError::PermissionRequired("Database key verification failed.".into()))?;
    let _check: i64 = conn
        .query_row("SELECT count(*) FROM sqlite_master;", [], |r| r.get(0))
        .map_err(|_| {
            CoreError::PermissionRequired(
                "Invalid database key or corrupted encrypted database.".into(),
            )
        })?;

    configure_connection(&conn)?;
    run_migrations(&conn, clock)?;
    Ok(conn)
}

/// Returns the active SQLCipher version string, or `None` if this connection
/// is running plain SQLite without SQLCipher.
pub fn query_cipher_version(conn: &Connection) -> Option<String> {
    conn.query_row("PRAGMA cipher_version;", [], |row| row.get(0))
        .ok()
        .filter(|s: &String| !s.is_empty())
}

/// Opens an ephemeral in-memory SQLite database with pragmas and migrations
/// applied (useful for tests or isolated sessions).
///
/// # Errors
/// Returns `CoreError::Storage` if initialization or migration fails.
pub fn open_in_memory(clock: &dyn Clock) -> CoreResult<Connection> {
    let conn = Connection::open_in_memory()
        .map_err(|e| CoreError::Storage(format!("Failed to open in-memory database: {e}")))?;
    configure_connection(&conn)?;
    run_migrations(&conn, clock)?;
    Ok(conn)
}

/// Applies SQLite connection pragmas for safety and desktop performance:
/// - `busy_timeout(5s)` waits briefly on lock contention instead of failing immediately.
/// - `foreign_keys = ON` enforces cascading deletes and referential integrity.
/// - `journal_mode = WAL` allows concurrent reads while writes append to the WAL.
/// - `synchronous = NORMAL` balances crash safety with fast writes under WAL.
fn configure_connection(conn: &Connection) -> CoreResult<()> {
    conn.busy_timeout(Duration::from_secs(5))
        .map_err(|e| CoreError::Storage(format!("Failed to set busy timeout: {e}")))?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;",
    )
    .map_err(|e| CoreError::Storage(format!("Failed to configure SQLite pragmas: {e}")))?;
    Ok(())
}

/// Ensures the `schema_migrations` ledger exists and applies every embedded
/// migration whose version is greater than the highest recorded version.
/// Each migration runs inside its own transaction so a failure leaves the
/// previous schema version intact.
fn run_migrations(conn: &Connection, clock: &dyn Clock) -> CoreResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version     INTEGER PRIMARY KEY,
            name        TEXT NOT NULL,
            applied_at  INTEGER NOT NULL
        );",
    )
    .map_err(|e| CoreError::Storage(format!("Failed to initialize migrations ledger: {e}")))?;

    let applied_max: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|e| CoreError::Storage(format!("Failed to query schema version: {e}")))?;

    // Refuse to open a database created by a newer app version to avoid data loss.
    if applied_max > CURRENT_SCHEMA_VERSION as i64 {
        return Err(CoreError::Storage(
            "Database schema is newer than this version of ClipVault.".to_string(),
        ));
    }

    for (version, name, sql) in MIGRATIONS {
        if *version <= applied_max {
            continue;
        }
        // Transaction boundary: apply the SQL batch and record its ledger row atomically.
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| CoreError::Storage(format!("Failed to begin migration transaction: {e}")))?;
        tx.execute_batch(sql)
            .map_err(|e| CoreError::Storage(format!("Migration {name} failed: {e}")))?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![version, name, clock.now_millis()],
        )
        .map_err(|e| CoreError::Storage(format!("Failed to record migration {name}: {e}")))?;
        tx.commit()
            .map_err(|e| CoreError::Storage(format!("Failed to commit migration {name}: {e}")))?;
    }

    Ok(())
}
