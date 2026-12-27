<div align="center">

<img src="public/brand/clipvault-icon.svg" alt="ClipVault Logo" width="84" height="84" />

# ClipVault

**Copy anything. Find everything. Paste instantly.**

An ultra-fast, 100% local, encrypted desktop clipboard history manager for Windows, macOS *(planned)*, and Linux *(planned)*.  
No accounts. No cloud sync. No telemetry. No plaintext fallback.

<p>
  <img src="https://img.shields.io/badge/version-0.2.0-8878FA?style=flat-square" alt="Version 0.2.0" />
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-4ADE80?style=flat-square" alt="Windows macOS Linux" />
  <img src="https://img.shields.io/badge/encryption-SQLCipher%20%2B%20AES--256--GCM-8878FA?style=flat-square" alt="SQLCipher and AES-256-GCM" />
  <img src="https://img.shields.io/badge/backups-age%20encrypted-8878FA?style=flat-square" alt="age encrypted backups" />
  <img src="https://img.shields.io/badge/license-MIT-35394A?style=flat-square" alt="MIT License" />
</p>

<p>
  <a href="#features">Features</a> ·
  <a href="#security--encryption">Security</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#development">Development</a> ·
  <a href="https://buymeacoffee.com/akshaytare">☕ Support</a>
</p>

</div>

---

## Overview

ClipVault turns your system clipboard into a searchable, encrypted local vault built with **Tauri 2**, **React 19**, **TypeScript**, **Tailwind CSS v4**, **Redux Toolkit**, **Rust**, and **SQLCipher** (statically linked OpenSSL 4.1.0 + FTS5).

Everything stays on your device—from instant full-text search and regex filtering to reusable `{{variable}}` snippets and encrypted `.cvbak.age` backups.

---

## Features

| Category | What You Get |
| --- | --- |
| **Event-Driven Capture** | Native Windows `WM_CLIPBOARDUPDATE` listener with `OpenClipboard` retry backoff and sequence checks. Captures text, code, URLs, emails, PNG images (prioritized before browser text/URL fallbacks), and `CF_HDROP` file references. |
| **Smart File-Ref Previews** | File Explorer image copies store lightweight paths only (never duplicating bytes), show safe read-only thumbnail previews (≤ 15 MB) with missing-file warnings, and appear under both **Files** and **Images**. |
| **Instant Search & Regex** | SQLite **FTS5** literal search with exact substring fallback, match-case (`Aa`), and safe bounded Rust `regex` mode (`.*`) with inline syntax validation. |
| **Quick Paste Overlay** | Press `Ctrl+Shift+Space` from anywhere. Draggable header bar, expand-to-full-window button, **Recent / Pinned / Favorites** tabs, `↑`/`↓` navigation, `Enter` & `Alt+1–9` paste, `Esc` dismiss, and safe manual-paste fallback. |
| **Organization & Snippets** | Retention-protected **Pins**, **Favorites**, **Collections** (filter & assign without losing items on delete), **Tags**, **Trash** (restore/purge/empty), and editable **Snippets** with live `{{variable}}` templates. |
| **Non-Destructive Transforms** | One-click `Trim`, `UPPER`, `lower`, `Format JSON`, and `Clean URL` (strips `utm_*`, `fbclid`, `gclid`, etc.) without altering stored originals. |
| **Midnight Violet UI** | Clean three-pane workspace with **Dark**, **Light**, and **System** themes, reduced-motion support, and native system tray integration. |

---

## Security & Encryption

ClipVault treats encryption as a **mandatory P0 foundation** with zero silent plaintext fallback:

| Layer | Protection |
| --- | --- |
| **Database & FTS5** | **SQLCipher** (`bundled-sqlcipher-vendored-openssl`, raw 256-bit key, `PRAGMA temp_store = MEMORY`, fail-closed on missing cipher or invalid key). |
| **Key Hierarchy** | 256-bit OS CSPRNG root key in `Zeroize`-on-drop memory with redacted `Debug`; HKDF-SHA-256 domain separation (`database`, `object`, per-object instance). |
| **Key Protection** | **Windows user-scoped DPAPI** (`CryptProtectData` / `CryptUnprotectData`, never machine-wide). Argon2id (64 MiB, 3 passes, 4 lanes) + AES-256-GCM key wrapping primitive for passphrase mode. |
| **Image Attachments** | Per-object **AES-256-GCM (`CVE1`)** envelopes with unique 96-bit nonces, 128-bit tags, and authenticated AAD. |
| **Portable Backups** | Mandatory **`age` passphrase-encrypted** archives (`.cvbak.age`, scrypt KDF, atomic swap). Plaintext backup export is disabled. |
| **Privacy Controls** | Explicit first-run consent, Private mode, pause/resume, confidential clipboard flags, per-app exclusions, strict unknown-source mode, best-effort secret detection, and **Vault Lock** (app + tray). |

> See [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md) for the full threat model and honest OS-level limits.

---

## Performance

Measured on a seeded **100,000-item** SQLite + FTS5 database (`src-tauri/tests/benchmark_100k.rs`, unoptimized debug build):

| Metric | Measured | Target | Status |
| --- | --- | --- | --- |
| Seed 100,000 items + FTS5 | `5,205 ms` | — | — |
| **FTS5 literal search (warm p95)** | **`0.86 ms`** | `≤ 50 ms` | **58× faster** |
| Paginated list (top 100 of 100k) | `87.86 ms` | — | Includes `COUNT(*)` |
| Bounded regex scan (25k cap, p50) | `378.50 ms` | Bounded / safe | Enforces 25k cap |

---

## Installation

Download the latest **`v0.2.0`** build directly from [GitHub Releases](https://github.com/akshay-tare/ClipVault/releases/tag/v0.2.0):

| Platform | Architecture | Format | Download |
| --- | --- | --- | --- |
| **Windows** | x64 | NSIS Setup (`.exe`) | [ClipVault_0.2.0_x64-setup.exe](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_x64-setup.exe) |
| **Windows** | x64 | Windows Installer (`.msi`) | [ClipVault_0.2.0_x64_en-US.msi](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_x64_en-US.msi) |
| **macOS** | Universal (Apple silicon + Intel) | Disk Image (`.dmg`) | [ClipVault_0.2.0_universal.dmg](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_universal.dmg) |
| **macOS** | Universal | App Archive (`.tar.gz`) | [ClipVault_universal.app.tar.gz](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_universal.app.tar.gz) |
| **Linux** | x86_64 | AppImage | [ClipVault_0.2.0_amd64.AppImage](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_amd64.AppImage) |
| **Linux** | x86_64 | Debian / Ubuntu (`.deb`) | [ClipVault_0.2.0_amd64.deb](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_amd64.deb) |
| **Linux** | x86_64 | Fedora / RHEL (`.rpm`) | [ClipVault-0.2.0-1.x86_64.rpm](https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault-0.2.0-1.x86_64.rpm) |

> **Website:** [https://akshay-tare.github.io/ClipVault/](https://akshay-tare.github.io/ClipVault/) · **Checksums:** [`SHA256SUMS.txt`](SHA256SUMS.txt)

Verify Windows installer integrity in PowerShell:

```powershell
Get-FileHash .\ClipVault_0.2.0_x64-setup.exe -Algorithm SHA256
```

---

## Keyboard Shortcuts

| Shortcut | Scope | Action |
| --- | --- | --- |
| `Ctrl + Shift + Space` | Global | Open / close **Quick Paste** |
| `Ctrl + Shift + H` | Global | Open full **History** window |
| `Ctrl + Shift + X` | Global | Pause / resume monitoring |
| `Ctrl + F` | Main window | Focus search box |
| `↑` / `↓` | Quick Paste | Navigate items |
| `Enter` / `Alt + 1–9` | Quick Paste | Paste selected or numbered item |
| `Esc` | Quick Paste | Clear search or dismiss overlay |

---

## Documentation

| Guide | Interactive HTML | Markdown |
| --- | --- | --- |
| **User Guide** | [`docs/user-guide/index.html`](docs/user-guide/index.html) | [`docs/user-guide/USER_GUIDE.md`](docs/user-guide/USER_GUIDE.md) |
| **Developer Guide** | [`docs/developer-guide/index.html`](docs/developer-guide/index.html) | [`docs/developer-guide/DEVELOPER_GUIDE.md`](docs/developer-guide/DEVELOPER_GUIDE.md) |
| **Security & Privacy** | — | [`SECURITY.md`](SECURITY.md) · [`PRIVACY.md`](PRIVACY.md) |
| **Release QA Checklist** | — | [`docs/RELEASE_CHECKLIST.md`](docs/RELEASE_CHECKLIST.md) |

---

## Development

### Prerequisites (Windows)
- **Node.js** 22+ and **pnpm** 10+
- **Rust** stable toolchain
- **Strawberry Perl** & **NASM** on `PATH` (for compiling `bundled-sqlcipher-vendored-openssl`):
  ```powershell
  winget install -e --id StrawberryPerl.StrawberryPerl
  winget install -e --id NASM.NASM
  ```

### Commands

```powershell
# Install dependencies & run frontend checks
pnpm install
pnpm lint
pnpm typecheck
pnpm test
pnpm build

# Run Rust core, SQLCipher security & 100k benchmark suites
cd src-tauri
cargo test --test core_integration --test security_integration
cargo test --test benchmark_100k -- --nocapture

# Launch integrated desktop app or build installers
cd ..
pnpm tauri dev
pnpm tauri build
```

---

## Repository Structure

```text
ClipVault/
├── src/                  # React 19 UI (Midnight Violet theme, Redux UI state, typed IPC)
├── src-tauri/            # Rust core, SQLCipher DB, DPAPI/CVE1/age crypto, Win32 adapters
├── docs/                 # User Guide, Developer Guide, and Release Checklist
├── landing-page/         # Separate static marketing/download website (not bundled)
├── .github/workflows/    # CI and multi-OS release pipelines
└── SHA256SUMS.txt        # Release installer checksums
```

---

## Platform Status

| Platform | Status | Notes |
| --- | --- | --- |
| **Windows (x64)** | ✅ **Ready (`v0.2.0`)** | Native `WM_CLIPBOARDUPDATE`, `CF_HDROP`, DPAPI, SQLCipher, MSI & NSIS installers |
| **macOS (Universal)** | 🧪 **Beta (`v0.2.0`)** | `.dmg` & `.tar.gz` installers built; native Keychain & Accessibility paste verification pending |
| **Linux (x86_64)** | 🧪 **Beta (`v0.2.0`)** | `.AppImage`, `.deb` & `.rpm` built; native Secret Service & X11/Wayland verification pending |

---

## Support

ClipVault is free, local, and ad-free. If it saves you time every day, you can support ongoing development:

<a href="https://buymeacoffee.com/akshaytare">
  <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FBBF24?style=for-the-badge&logo=buy-me-a-coffee&logoColor=101118" alt="Buy Me a Coffee" />
</a>

---

## License

Released under the [MIT License](LICENSE).
