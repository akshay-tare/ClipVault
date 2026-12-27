# ClipVault Developer Guide

**Version:** 0.1.0  
**Stack:** Tauri 2 · React 19 · TypeScript · Tailwind CSS v4 · Redux Toolkit · Rust · SQLCipher (`bundled-sqlcipher-vendored-openssl`)

---

## 1. Architecture Overview

ClipVault separates the **UI renderer** (`src/`) from the **authoritative native core** (`src-tauri/`). The renderer never accesses SQLite, raw keys, OS clipboard APIs, or arbitrary filesystem paths directly.

```text
React Renderer (src/)
   └─ shared/ipc/client.ts          ← Sole frontend native boundary
         │  Typed Tauri invoke() + revision-only events
         ▼
Tauri Commands (src-tauri/src/commands/)
   └─ Core Use Cases & Policies (src-tauri/src/core/)
         └─ Port Traits (src-tauri/src/ports/)
               ├─ Platform Adapters (src-tauri/src/platform/)   ← Win32, generic
               └─ Storage & Crypto (src-tauri/src/storage/)     ← SQLCipher, DPAPI, CVE1, age
```

### Non-Negotiable Boundaries
- **No browser persistence:** Redux Toolkit holds ephemeral UI state only (never clipboard payloads or passphrases in `localStorage`/`IndexedDB`).
- **Revision-only events:** `history:changed`, `monitoring:changed`, and `settings:changed` carry `{ revision, reason }` only—never clipboard content.
- **Fail closed:** Missing SQLCipher, wrong DB key, corrupted `CVE1` envelope, or wrong `age` backup passphrase never fall back to plaintext.

---

## 2. Repository Structure

```text
ClipVault/
├── src/                           # React 19 + TypeScript + Tailwind v4
│   ├── app/
│   │   ├── App.tsx                # Routes WebView label ('main' vs 'quick-paste')
│   │   ├── store/                 # Redux Toolkit UI slice & hooks
│   │   └── windows/MainWindow.tsx # 3-pane workspace, Collections, Lock screen, Tray status
│   ├── entities/                  # Shared DTO types & format labels
│   ├── features/                  # history, item-inspector, quick-paste, snippets, settings, onboarding
│   └── shared/                    # ipc/client.ts, ui/, lib/, styles/tokens.css
├── src-tauri/                     # Rust native core + Tauri 2 shell
│   ├── capabilities/              # Per-window ACLs (main.json, quick-paste.json)
│   ├── migrations/                # Numbered forward-only SQL migrations (0001–0004)
│   ├── src/
│   │   ├── app/state.rs           # Managed AppState, VaultStateKind, generation counter
│   │   ├── commands/mod.rs        # Thin Tauri IPC command handlers
│   │   ├── contracts/             # DTOs, PublicError, revision events
│   │   ├── core/                  # classification, dedup, privacy, regex, settings, snippets, transforms
│   │   ├── platform/              # windows.rs (WM_CLIPBOARDUPDATE, CF_HDROP, focus, SendInput), generic.rs
│   │   ├── ports/platform.rs      # FocusAdapter, PasteInputAdapter, ClipboardWatcher, Capabilities
│   │   ├── storage/
│   │   │   ├── database.rs        # SQLCipher open_encrypted_database + migrations
│   │   │   ├── encryption/        # keys.rs, envelope.rs (CVE1), dpapi.rs, bootstrap.rs
│   │   │   ├── paths.rs           # OS user-scoped data dirs
│   │   │   └── repository.rs      # Serialized SQLite/FTS5/attachment/age-backup store
│   │   ├── workers/capture_worker.rs
│   │   ├── lib.rs                 # Bootstrap, DPAPI/SQLCipher startup, tray, shortcuts
│   │   └── main.rs
│   └── tests/                     # core_integration, security_integration, benchmark_100k
├── docs/                          # user-guide/, developer-guide/, RELEASE_CHECKLIST.md
├── landing-page/                  # Separate static React/Vite website
└── .github/workflows/             # ci.yml, release.yml
```

---

## 3. Database Schema & Migrations

Migrations live in `src-tauri/migrations/` and run forward-only inside transactions (`CURRENT_SCHEMA_VERSION = 4`).

| Version | File | Tables |
| --- | --- | --- |
| `0001` | `0001_initial_schema.sql` | `schema_migrations`, `source_apps`, `attachments`, `clipboard_items`, `item_payloads` |
| `0002` | `0002_search_index.sql` | `search_fts` (contentless FTS5, `unicode61`), `search_index_map` |
| `0003` | `0003_preferences.sql` | `preferences`, `privacy_exclusions` |
| `0004` | `0004_p1_organization.sql` | `collections`, `item_collections`, `tags`, `item_tags`, `snippets` |

### Important SQLite Notes
- **Contentless FTS5 resets:** Use `INSERT INTO search_fts(search_fts) VALUES('delete-all');` (plain `DELETE FROM search_fts` errors on contentless FTS5).
- **Image filter includes image `file_ref` items:** `build_filter_clause` matches `ci.format_kind = 'image'` **or** `file_ref` entries ending in `.png`/`.jpg`/`.jpeg`/`.webp`/`.gif`/`.bmp`.
- **SQLCipher pragmas:** `open_encrypted_database` checks `PRAGMA cipher_version`, applies raw 256-bit hex key (`PRAGMA key = "x'...'"`), sets `PRAGMA temp_store = MEMORY`, and verifies `SELECT count(*) FROM sqlite_master` before running migrations.

---

## 4. Encryption & Key Hierarchy

| Layer | Algorithm / Mechanism | Module |
| --- | --- | --- |
| Root key | 256-bit OS CSPRNG (`getrandom`), `Zeroize` on drop, redacted `Debug` | `storage/encryption/keys.rs` |
| Domain separation | HKDF-SHA-256 (`clipvault-v1:database`, `clipvault-v1:object`, `object-instance:{id}`) | `storage/encryption/keys.rs` |
| OS key protection | Windows user-scoped DPAPI (`CryptProtectData` / `CryptUnprotectData`) | `storage/encryption/dpapi.rs` |
| Passphrase KDF | Argon2id (64 MiB, 3 passes, 4 lanes; strict upper bounds enforced) | `storage/encryption/keys.rs` |
| Database & FTS5 | SQLCipher (`bundled-sqlcipher-vendored-openssl`, OpenSSL 4.1.0 static) | `storage/database.rs` |
| Attachment files | AES-256-GCM (`CVE1` magic + 96-bit nonce + ciphertext/128-bit tag, AAD binds `v1\|vault\|object\|purpose`) | `storage/encryption/envelope.rs` |
| Portable backups | Standard `age` passphrase-encrypted stream (`.cvbak.age`, scrypt KDF, atomic `.age.tmp` swap) | `storage/repository.rs` |

> **Bootstrap manifest (`vault.bootstrap.json`):** Stores only non-secret metadata (version, `vaultId`, `mode`, wrapped key, optional salt/nonce/KDF params). Never stores plaintext keys, passphrases, or clipboard data.

---

## 5. Native Windows Capture & Paste Pipeline

- **Listener:** Dedicated hidden `HWND_MESSAGE` window registered with `AddClipboardFormatListener`, waking the capture worker via `Condvar` on `WM_CLIPBOARDUPDATE`.
- **Busy-clipboard retry:** `read_file_references()` retries `OpenClipboard` up to **5× (15 ms backoff)**; `last_seq` advances only after a successful capture or explicit policy gate skip.
- **Format priority:** `CF_HDROP` file refs → `arboard::get_image()` (PNG-encoded, 64M-pixel cap) → `arboard::get_text()`.
- **Self-capture suppression:** `copy_item` records the written payload's BLAKE3 hash so ClipVault doesn't re-capture its own paste/copy.
- **Focus & paste:** Global hotkey saves `GetForegroundWindow()`. On `Enter` / `Alt+1–9`, Quick Paste hides, restores verified target with `SetForegroundWindow`, waits 60 ms, and sends `Ctrl+V` via `SendInput`. Protected/elevated targets fall back cleanly to clipboard copy.

---

## 6. IPC Command Reference

All commands serialize DTOs as `camelCase` and return structured `PublicError { code, message, retryable, requestId }`.

| Group | Commands |
| --- | --- |
| History | `history_list`, `history_get`, `history_pin`, `history_favorite`, `history_delete`, `history_clear_unpinned` |
| Search | `search_items`, `search_validate_regex` |
| Reuse | `copy_item`, `paste_item` |
| Monitoring | `monitoring_status`, `monitoring_set_paused`, `monitoring_set_private_mode` |
| Settings & Privacy | `settings_get`, `settings_update`, `shortcuts_status`, `privacy_exclusions_list`, `privacy_exclusions_add`, `privacy_exclusions_remove` |
| Trash & Storage | `trash_list`, `trash_restore`, `trash_delete_permanently`, `trash_empty`, `storage_usage`, `data_full_reset` |
| Backups (encrypted) | `backup_export`, `backup_inspect`, `backup_restore` *(all require `passphrase`)* |
| Vault | `vault_status`, `vault_lock`, `vault_unlock` |
| Organization (P1) | `collections_list`, `collections_create`, `collections_delete`, `item_collections_get`, `item_collection_set`, `item_tags_get`, `item_tag_add`, `item_tag_remove`, `snippets_list`, `snippets_upsert`, `snippets_delete`, `snippet_render`, `transform_text` |
| Platform & Windows | `platform_capabilities`, `window_hide_quick_paste`, `window_open_main` |

---

## 7. Local Development & Testing

### Prerequisites (Windows)
- Node.js 22+, `pnpm` 10+
- Rust stable toolchain
- Strawberry Perl & NASM on `PATH` (for `bundled-sqlcipher-vendored-openssl`):
  ```powershell
  winget install -e --id StrawberryPerl.StrawberryPerl
  winget install -e --id NASM.NASM
  ```

### Commands
```powershell
# Frontend quality gates
pnpm install
pnpm lint
pnpm typecheck
pnpm test
pnpm build

# Rust tests (core + SQLCipher security + 100k benchmark)
cd src-tauri
cargo test --test core_integration --test security_integration
cargo test --test benchmark_100k -- --nocapture

# Desktop dev & release builds
cd ..
pnpm tauri dev
pnpm tauri build
```

---

## 8. Adding a New Platform Adapter

1. Create `src-tauri/src/platform/macos.rs` or `linux.rs` implementing `FocusAdapter`, `PasteInputAdapter`, `ClipboardWatcher`, and `PlatformCapabilitiesProvider`.
2. Add OS-native key protection in `src-tauri/src/storage/encryption/` (macOS Keychain / Linux Secret Service). Fail closed when unavailable—never add a plaintext provider.
3. Update `src-tauri/src/platform/mod.rs` to select the adapter via `#[cfg(target_os = "...")]`.
4. Add platform smoke checks and test X11 and Wayland separately on Linux.

---

## Support

- ☕ [Buy Me a Coffee](https://buymeacoffee.com/akshaytare)
