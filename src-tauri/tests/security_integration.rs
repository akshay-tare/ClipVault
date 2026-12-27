use clipvault_lib::storage::encryption::bootstrap::{ProtectionMode, VaultBootstrap};
use clipvault_lib::storage::encryption::envelope::{decrypt_object, encrypt_object};
use clipvault_lib::storage::encryption::keys::{KdfParams, VaultKeys};
use std::io::{Read, Write};
use tempfile::TempDir;

#[test]
fn vault_keys_domain_separation_and_redacted_debug() {
    let keys = VaultKeys::generate("vault-test-1").expect("generate");
    assert_ne!(keys.db_key_bytes(), keys.object_key_bytes());
    assert_ne!(keys.root_key_bytes(), keys.db_key_bytes());

    let k1 = keys
        .derive_object_instance_key("vault-test-1", "obj-1")
        .expect("k1");
    let k2 = keys
        .derive_object_instance_key("vault-test-1", "obj-2")
        .expect("k2");
    assert_ne!(k1.as_ref(), k2.as_ref());

    let dbg = format!("{keys:?}");
    assert!(dbg.contains("[REDACTED]"));
}

#[test]
fn object_envelope_roundtrip_and_tamper_detection() {
    let keys = VaultKeys::generate("vault-env-1").expect("generate");
    let secret = b"SENTINEL_CLIPBOARD_SECRET_VALUE_12345";

    let env1 = encrypt_object(&keys, "vault-env-1", "obj-a", "attachment", secret).expect("enc1");
    let env2 = encrypt_object(&keys, "vault-env-1", "obj-a", "attachment", secret).expect("enc2");
    // Fresh random nonce every encryption
    assert_ne!(env1, env2);
    // Ciphertext must not contain plaintext sentinel
    assert!(!env1.windows(secret.len()).any(|w| w == secret));

    let dec = decrypt_object(&keys, "vault-env-1", "obj-a", "attachment", &env1).expect("dec");
    assert_eq!(dec, secret);

    // Wrong object ID / vault ID / purpose must fail authentication
    assert!(decrypt_object(&keys, "vault-env-1", "obj-b", "attachment", &env1).is_err());
    assert!(decrypt_object(&keys, "vault-other", "obj-a", "attachment", &env1).is_err());
    assert!(decrypt_object(&keys, "vault-env-1", "obj-a", "thumbnail", &env1).is_err());

    // Tampered ciphertext must fail authentication
    let mut tampered = env1.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xFF;
    assert!(decrypt_object(&keys, "vault-env-1", "obj-a", "attachment", &tampered).is_err());
}

#[test]
fn passphrase_bootstrap_unlock_and_wrong_password_rejection() {
    let tmp = TempDir::new().expect("tempdir");
    let path = tmp.path().join("vault.bootstrap.json");

    // Lighter parameters ONLY for fast unit testing
    let test_kdf = KdfParams {
        algorithm: "argon2id".to_string(),
        version: 19,
        m_cost_kib: 1024,
        t_cost: 1,
        p_cost: 1,
    };

    let keys = VaultKeys::generate("vault-pw-1").expect("gen");
    let manifest =
        VaultBootstrap::provision_passphrase("vault-pw-1".to_string(), &keys, "correct-horse-9", test_kdf)
            .expect("provision");
    assert_eq!(manifest.mode, ProtectionMode::Passphrase);
    manifest.save_atomic(&path).expect("save");

    let loaded = VaultBootstrap::load(&path).expect("load").expect("present");
    let unlocked = loaded.unlock(Some("correct-horse-9")).expect("unlock");
    assert_eq!(unlocked.root_key_bytes(), keys.root_key_bytes());

    assert!(loaded.unlock(Some("wrong-passphrase")).is_err());
    assert!(loaded.unlock(None).is_err());

    // Reject oversized KDF parameters
    let bad_kdf = KdfParams {
        m_cost_kib: 999_999,
        ..Default::default()
    };
    assert!(bad_kdf.validate().is_err());
}

#[cfg(target_os = "windows")]
#[test]
fn windows_dpapi_os_protected_roundtrip() {
    let tmp = TempDir::new().expect("tempdir");
    let path = tmp.path().join("vault.dpapi.json");

    let keys = VaultKeys::generate("vault-dpapi-1").expect("gen");
    let manifest =
        VaultBootstrap::provision_os_protected("vault-dpapi-1".to_string(), &keys).expect("dpapi");
    assert_eq!(manifest.mode, ProtectionMode::OsProtected);
    manifest.save_atomic(&path).expect("save");

    let loaded = VaultBootstrap::load(&path).expect("load").expect("present");
    let unlocked = loaded.unlock(None).expect("dpapi unlock");
    assert_eq!(unlocked.root_key_bytes(), keys.root_key_bytes());
}

#[test]
fn age_passphrase_encrypted_backup_roundtrip() {
    let sentinel = b"SENTINEL_BACKUP_PAYLOAD_999";
    let passphrase = age::secrecy::SecretString::from("strong-backup-passphrase".to_string());

    let encryptor = age::Encryptor::with_user_passphrase(passphrase.clone());
    let mut encrypted = Vec::new();
    let mut writer = encryptor.wrap_output(&mut encrypted).expect("wrap");
    writer.write_all(sentinel).expect("write");
    writer.finish().expect("finish");

    assert!(!encrypted.windows(sentinel.len()).any(|w| w == sentinel));

    // Correct passphrase decrypts
    let decryptor = age::Decryptor::new(&encrypted[..]).expect("decryptor");
    let mut decrypted = Vec::new();
    let mut reader = decryptor
        .decrypt(std::iter::once(&age::scrypt::Identity::new(passphrase) as &dyn age::Identity))
        .expect("decrypt");
    reader.read_to_end(&mut decrypted).expect("read");
    assert_eq!(decrypted, sentinel);

    // Wrong passphrase fails
    let wrong = age::secrecy::SecretString::from("wrong-backup-passphrase".to_string());
    let decryptor_bad = age::Decryptor::new(&encrypted[..]).expect("decryptor2");
    assert!(decryptor_bad
        .decrypt(std::iter::once(&age::scrypt::Identity::new(wrong) as &dyn age::Identity))
        .is_err());
}

#[test]
fn store_encrypts_attachments_on_disk_with_cve1_envelope() {
    use clipvault_lib::contracts::dto::FormatKind;
    use clipvault_lib::storage::database::open_database;
    use clipvault_lib::storage::paths::AppPaths;
    use clipvault_lib::storage::repository::{InsertCaptureInput, Store};
    use clipvault_lib::support::clock::SystemClock;
    use std::sync::Arc;

    let tmp = TempDir::new().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().to_path_buf()).expect("paths");
    let conn = open_database(&paths.database_file, &SystemClock).expect("db");
    let store = Store::new(conn, paths);

    let keys = Arc::new(VaultKeys::generate("vault-att-1").expect("gen"));
    store.set_encryption_context("vault-att-1".to_string(), keys);

    let png_bytes: Vec<u8> = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8,
        6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 0, 1, 0, 0, 5,
        0, 1, 13, 10, 45, 180, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let (id, _) = store
        .insert_capture(InsertCaptureInput {
            format_kind: FormatKind::Image,
            title: "Encrypted PNG".to_string(),
            preview_text: "Encrypted PNG".to_string(),
            mime_type: "image/png".to_string(),
            payload_hash: "enc-img-hash".to_string(),
            size_bytes: png_bytes.len() as i64,
            char_count: 0,
            is_sensitive: false,
            source_app: None,
            text_value: None,
            image_bytes: Some(png_bytes),
            image_width: Some(1),
            image_height: Some(1),
            keep_duplicates: false,
            now_ms: 1_700_000_000_000,
        })
        .expect("insert encrypted image");

    // Raw file on disk must be CVE1 ciphertext, NOT plaintext PNG header
    let entry = std::fs::read_dir(tmp.path().join("attachments"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let on_disk = std::fs::read(entry.path()).expect("read disk file");
    assert!(on_disk.starts_with(b"CVE1"), "expected CVE1 envelope magic");
    assert!(!on_disk.windows(4).any(|w| w == [137, 80, 78, 71]));

    // Unlocked detail decrypts properly
    let detail = store.get_item_detail(&id).expect("detail");
    assert!(detail
        .image_data_url
        .as_deref()
        .unwrap_or("")
        .starts_with("data:image/png;base64,"));

    // Locking clears encryption context so image bytes cannot be decrypted
    store.clear_encryption_context();
    let locked_detail = store.get_item_detail(&id).expect("locked detail");
    assert!(locked_detail.image_data_url.is_none());
}

#[test]
fn sqlcipher_encrypts_database_pages_and_rejects_wrong_key() {
    use clipvault_lib::contracts::dto::FormatKind;
    use clipvault_lib::storage::database::{open_encrypted_database, query_cipher_version};
    use clipvault_lib::storage::paths::AppPaths;
    use clipvault_lib::storage::repository::{InsertCaptureInput, Store};
    use clipvault_lib::support::clock::SystemClock;

    let tmp = TempDir::new().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().to_path_buf()).expect("paths");
    let keys = VaultKeys::generate("vault-sqlcipher-1").expect("gen");
    let wrong_keys = VaultKeys::generate("vault-sqlcipher-wrong").expect("gen2");

    let sentinel = "SQLCIPHER_CANARY_PLAINTEXT_MUST_NOT_APPEAR_ON_DISK_778899";

    {
        let conn = open_encrypted_database(&paths.database_file, keys.db_key_bytes(), &SystemClock)
            .expect("open sqlcipher db");
        assert!(
            query_cipher_version(&conn).is_some(),
            "expected SQLCipher cipher_version to be present"
        );
        let store = Store::new(conn, paths.clone());
        store
            .insert_capture(InsertCaptureInput {
                format_kind: FormatKind::Text,
                title: sentinel.to_string(),
                preview_text: sentinel.to_string(),
                mime_type: "text/plain".to_string(),
                payload_hash: "sqlcipher-canary-hash".to_string(),
                size_bytes: sentinel.len() as i64,
                char_count: sentinel.len() as i64,
                is_sensitive: false,
                source_app: None,
                text_value: Some(sentinel.to_string()),
                image_bytes: None,
                image_width: None,
                image_height: None,
                keep_duplicates: false,
                now_ms: 1_700_000_000_000,
            })
            .expect("insert sentinel");
    }

    // Canary scan on raw SQLite database + WAL files on disk
    for file in [
        paths.database_file.clone(),
        paths.database_dir.join("clipvault.sqlite3-wal"),
    ] {
        if file.exists() {
            let bytes = std::fs::read(&file).expect("read db file");
            assert!(
                !bytes.windows(sentinel.len()).any(|w| w == sentinel.as_bytes()),
                "plaintext sentinel leaked in {:?}",
                file
            );
        }
    }

    // Wrong key MUST fail closed
    assert!(
        open_encrypted_database(&paths.database_file, wrong_keys.db_key_bytes(), &SystemClock)
            .is_err(),
        "wrong key must not open encrypted SQLCipher database"
    );

    // Correct key MUST recover the sentinel
    let reopened = open_encrypted_database(&paths.database_file, keys.db_key_bytes(), &SystemClock)
        .expect("reopen with valid key");
    let store = Store::new(reopened, paths);
    let page = store
        .list_history(&clipvault_lib::contracts::dto::HistoryFilterDto::default(), false)
        .expect("list");
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].title, sentinel);
}
