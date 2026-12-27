# ClipVault — Progress & Roadmap

> Last updated: **2026-12-27** · Current release: **[v0.3.0](https://github.com/akshay-tare/ClipVault/releases/tag/v0.3.0)** · Live site: **[akshay-tare.github.io/ClipVault](https://akshay-tare.github.io/ClipVault/)**

A living snapshot of what is done, what is verified, and what is still pending so we can pick right back up cleanly.

---

## Snapshot & Key Links

| Item | Location / Status |
| --- | --- |
| Public repository | `https://github.com/akshay-tare/ClipVault` |
| Private specs & design archive | `https://github.com/akshay-tare/ClipVault-Docs` (mirrored locally in gitignored `Reference/`) |
| Landing page (GitHub Pages) | `https://akshay-tare.github.io/ClipVault/` |
| Latest release | `v0.3.0` (Windows `.exe`/`.msi`, macOS universal `.dmg`/`.tar.gz`, Linux `.AppImage`/`.deb`/`.rpm`) |
| Main branch protection | Ruleset `#30631224` — requires PR + `Frontend (Lint, Typecheck, Test, Build)` + `Rust & SQLCipher (Windows)` |
| Release tag protection | Ruleset `#30631226` — protects `v*` tags |
| Support | `https://buymeacoffee.com/akshaytare` |

---

## Completed

### Core Desktop App (P0 + P1 + `v0.2.0` Polish)

- [x] **Tauri 2 + React 19 + TypeScript + Tailwind CSS v4 + Redux Toolkit + Rust** desktop shell
- [x] **Windows clipboard capture:** Native `WM_CLIPBOARDUPDATE` listener with 5× `OpenClipboard` retry backoff
- [x] **File references (`CF_HDROP`):** Path-only storage; image `file_ref` items show ≤15 MB read-only preview with missing-file warning and appear under both **Files** and **Images** filters
- [x] **Image capture & paste:** PNG capture prioritized before text/URL fallbacks; PNG write-back via `arboard::set_image`
- [x] **Quick Paste overlay:** Default hotkey **`Ctrl+Shift+Space`** (`CmdOrCtrl+Shift+Space` on macOS), draggable header, expand button, tray left-click opens full window
- [x] **Search & organization:** Numbered SQL migrations `0001`–`0004`, SQLite FTS5 (`unicode61`), collections, tags, editable `{{variable}}` snippets
- [x] **Non-destructive transforms:** `trim`, `uppercase`, `lowercase`, `title_case`, `collapse_whitespace`, `json_pretty`, `json_minify`, `url_clean`
- [x] **CSV export:** Excel-compatible UTF-8 BOM, RFC 4180 quoting, formula-injection neutralization, omits sensitive items, explicit plaintext confirmation
- [x] **`v0.2.0` UI polish:**
  - [x] Passphrase mode switcher UI (DPAPI ↔ Argon2id) in `SettingsView.tsx`
  - [x] Date-range filter chips (`All time` / `Today` / `Last 7 days`)
  - [x] Source-app dropdown filter
  - [x] Multi-select bulk actions (`Ctrl+Click` → Pin / Delete / Clear)
  - [x] Dedicated **Paste as plain text** button
  - [x] Closable narrow-window Inspector drawer (`<1024 px`)
  - [x] Interactive global **Shortcut Recorder**

### Security Architecture (Mandatory P0)

- [x] **SQLCipher encryption at rest:** `bundled-sqlcipher-vendored-openssl` (OpenSSL statically linked), `PRAGMA temp_store = MEMORY`, fail-closed startup
- [x] **Key hierarchy & zeroization:** `src-tauri/src/storage/encryption/keys.rs`
- [x] **Per-object envelopes:** AES-256-GCM `CVE1` envelopes (`envelope.rs`)
- [x] **Windows OS key protection:** User-scoped DPAPI (`dpapi.rs`) + atomic non-secret `vault.bootstrap.json` (`bootstrap.rs`)
- [x] **Encrypted backups:** Mandatory `age` passphrase-encrypted backups (`.cvbak.age`)
- [x] **Vault Lock / Unlock:** `vault_status`, `vault_lock`, `vault_unlock`, `vault_change_protection`
- [x] **Confidential clipboard flags:** Sensitive source handling & skip logic

### Documentation, Landing Page & Repo Hygiene

- [x] [README.md](../README.md), [LICENSE](../LICENSE) (MIT), [PRIVACY.md](../PRIVACY.md), [SECURITY.md](../SECURITY.md), [SHA256SUMS.txt](../SHA256SUMS.txt), [RELEASE_CHECKLIST.md](./RELEASE_CHECKLIST.md)
- [x] Interactive HTML + Markdown guides: [User Guide](./user-guide/USER_GUIDE.md) and [Developer Guide](./developer-guide/DEVELOPER_GUIDE.md)
- [x] **Landing page (`landing-page/`):** Midnight Violet palette, background gradients, subtle grid texture, violet glows, keycaps, `v0.2.0` download cards, FAQ accordion, final CTA banner, and 3 app screenshots (`history.png`, `quick-paste.png`, `privacy.png`) deployed via GitHub Pages (PR #32, commit `83e4b83`)
- [x] **GitHub Actions:**
  - `ci.yml` — Frontend (`pnpm lint`, `typecheck`, `test`, `build`) + Rust & SQLCipher (Windows)
  - `release.yml` — Triggered on `v*` tags / published releases / manual dispatch with global `cancel-in-progress: true`
  - `pages.yml` — Auto-deploys `landing-page/` on merge to `main`
- [x] **Dependabot & governance:** Grouped monthly minor/patch updates ignoring major bumps; `CODEOWNERS` and PR template in place
- [x] **Private specs hygiene:** `Reference/` added to `.gitignore` and purged from public Git history on `main`, `v0.1.0`, and `v0.1.1`

### Verification & Benchmarks

- **Frontend:** `pnpm lint` (0 errors, 0 warnings), `pnpm typecheck`, `pnpm test` (2/2), `pnpm build`
- **Rust:** **17/17** integration & security tests passing (`core_integration` 10/10, `security_integration` 7/7 including SQLCipher canary scan, wrong-key rejection, DPAPI, `CVE1` attachments, `age` backups, CSV export)
- **100k-item benchmark** (`src-tauri/tests/benchmark_100k.rs`, debug build):
  - Seed: `5,205 ms`
  - **FTS5 literal search warm p95:** **`0.86 ms`** (target ≤ `50 ms`)
  - List top 100: `87.86 ms`
  - Regex 25k scan p50: `378.50 ms`

---

## Pending / Roadmap

### Cross-Platform Verification & Native Providers

- [ ] **macOS Keychain** native key provider + runtime Accessibility paste adapter verification
- [ ] **Linux Secret Service** native key provider + X11 / Wayland compositor paste verification
- [ ] End-to-end runtime testing of installers on clean macOS and Linux environments

### Release Signing & CI Maintenance

- [ ] **Windows code-signing certificate** secret configured in GitHub Actions to eliminate SmartScreen warnings
- [x] **GitHub Actions Node.js 24 upgrade:** Updated `actions/checkout@v7`, `actions/setup-node@v7`, `pnpm/action-setup@v6`, `actions/upload-pages-artifact@v5`, and `actions/deploy-pages@v5` across `ci.yml`, `release.yml`, and `pages.yml`

### Optional P2 Features

- [ ] Offline OCR for captured image items
- [x] Local usage stats dashboard (100% offline — summary cards, 14-day capture chart, type breakdown, top source apps)
- [x] User-defined automation rules (auto-tag / auto-pin / auto-favorite / transform / skip rules on capture, safe regex, quick presets)

---

## Quick Resume Reference

### Common Commands

```powershell
# Frontend checks
pnpm lint; pnpm typecheck; pnpm test; pnpm build

# Landing page build
Set-Location landing-page; pnpm build

# Rust tests (requires Strawberry Perl / OpenSSL for vendored SQLCipher on Windows)
Set-Location src-tauri; cargo test

# 100k benchmark
Set-Location src-tauri; cargo test --test benchmark_100k -- --ignored --nocapture
```

### Workflow Rules to Remember

- **Never push `Reference/`** to this public repo (keep it local/gitignored; private backup lives in `akshay-tare/ClipVault-Docs`).
- **Never push directly to `main`** — create a feature branch, open a PR, wait for both CI checks to pass, then squash-merge.
- **Releases** are triggered automatically when pushing a `v*` tag (after merging to `main` and checking [RELEASE_CHECKLIST.md](./RELEASE_CHECKLIST.md)).
