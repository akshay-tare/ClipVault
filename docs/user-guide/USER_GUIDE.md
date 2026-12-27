# ClipVault User Guide

**Version:** 0.1.0 (Windows x64)  
**Tagline:** *Copy anything. Find everything. Paste instantly.*

ClipVault is an ultra-fast, 100% local, encrypted desktop clipboard manager. Everything you copy is stored exclusively on your computer—with **no account, no cloud sync, no telemetry, and no network connection required**.

---

## Table of Contents

1. [Getting Started & Installation](#1-getting-started--installation)
2. [Workspace Tour](#2-workspace-tour)
3. [What ClipVault Captures](#3-what-clipvault-captures)
4. [Search, Regex & Filtering](#4-search-regex--filtering)
5. [Quick Paste Overlay](#5-quick-paste-overlay)
6. [Pins, Favorites, Collections & Tags](#6-pins-favorites-collections--tags)
7. [Reusable Snippets & Template Variables](#7-reusable-snippets--template-variables)
8. [Non-Destructive Transforms](#8-non-destructive-transforms)
9. [Privacy, Security & Encryption](#9-privacy-security--encryption)
10. [Storage, Retention, Trash & Encrypted Backups](#10-storage-retention-trash--encrypted-backups)
11. [Keyboard Shortcuts Reference](#11-keyboard-shortcuts-reference)
12. [Troubleshooting & FAQ](#12-troubleshooting--faq)

---

## 1. Getting Started & Installation

### System Requirements
- **Windows 10 or Windows 11 (x64)**
- Works completely offline after installation (all assets, SQLCipher, and OpenSSL libraries are bundled inside the app).

### Choose Your Installer
| Installer | Size | Best For |
| --- | --- | --- |
| `ClipVault_0.1.0_x64-setup.exe` | 3.50 MiB | Standard personal installation (NSIS setup wizard) |
| `ClipVault_0.1.0_x64_en-US.msi` | 4.68 MiB | Enterprise / Windows Installer deployments |

> **Tip — Verify Checksums**  
> Compare the installer's SHA-256 hash against `SHA256SUMS.txt` using PowerShell:
> ```powershell
> Get-FileHash .\ClipVault_0.1.0_x64-setup.exe -Algorithm SHA256
> ```

### First-Run Consent
On first launch, ClipVault shows a clear onboarding screen explaining:
- History is **100% local** and encrypted at rest with **SQLCipher** and **Windows DPAPI**.
- Clipboard monitoring stays **off** until you click **Enable clipboard monitoring**.
- Closing the main window hides ClipVault to the **system tray** so background capture continues. Use **Quit ClipVault** in the tray menu to exit completely.

---

## 2. Workspace Tour

The main ClipVault window uses a refined **Midnight Violet** three-pane layout (dark, light, and system themes supported):

| Area | Purpose |
| --- | --- |
| **Left Sidebar** | Navigate **History**, **Pinned**, **Favorites**, **Snippets**, **Collections**, **Types** (`Text`, `Code`, `Links`, `Images`, `Files`), **Trash**, and **Settings**. |
| **Center List** | Search bar, regex/case toggles, type filter chips, sort selector, and date-grouped clipboard items. |
| **Right Inspector** | Full preview (text, code, URL, image, or file path + thumbnail), **Paste** / **Copy** buttons, **Pin** / **Favorite** / **Delete**, non-destructive **Transforms**, metadata, **Collections**, and **Tags**. *(Visible when window width is ≥ 1024 px.)* |
| **Bottom Status Strip** | Monitoring toggle (**Active** / **Paused** / **Private mode**), **100% local** badge, **Lock** button, total item count, and active Quick Paste shortcut hint. |

### System Tray Controls
- **Left-click tray icon:** Opens, unminimizes, and focuses the full **ClipVault** window.
- **Right-click tray icon:** Access **Open ClipVault**, **Open Quick Paste (`Ctrl+Shift+Space`)**, **Pause / Resume Monitoring**, **Toggle Private Mode**, **Lock Vault**, and **Quit ClipVault**.

---

## 3. What ClipVault Captures

ClipVault uses a native Windows `WM_CLIPBOARDUPDATE` listener with automatic retry when another application briefly holds the clipboard open.

| Format | How It Is Captured | Notes |
| --- | --- | --- |
| **Plain Text** | Unicode UTF-8 text | Exact whitespace and casing are preserved for deduplication. |
| **Links (URL)** | Single-line `http://` or `https://` | Displayed safely without fetching remote previews. |
| **Email** | Single-token `name@domain.tld` | Classified automatically. |
| **Code** | Valid JSON, single-line CLI commands (`npm`, `pnpm`, `yarn`, `cargo`, `git`, `curl`, `docker`), or text scoring ≥ 2 on code markers (`fn `, `const `, `function `, `SELECT `, `=>`, `===`, braces, multi-line `;`, etc.) | Non-destructive classification—original text is never altered. |
| **Images** | Screenshots (`Win+Shift+S`), browser **Copy image**, Paint/Photos `Ctrl+C` | Checked **before** text/URL fallbacks so browser images save as encrypted PNG attachments (`CVE1`). |
| **File References** | Files copied from Windows File Explorer (`CF_HDROP`) | Stores **paths only** (never copies file bytes into the vault). |

> **Image Files Copied from File Explorer**  
> When you press `Ctrl+C` on an image file (`.png`, `.jpg`, `.jpeg`, `.webp`, `.gif`, `.bmp`) in File Explorer, Windows places only the **file path** on the clipboard—not raw pixels.
> - ClipVault keeps it lightweight under **Files** *and* also surfaces it under **Images**.
> - Selecting it in the **Inspector** renders a safe read-only thumbnail preview (up to **15 MB**).
> - If the original file is moved or deleted later, an amber warning appears: *"Original image file could not be found…"*

### Exact Deduplication
When **Keep duplicate entries** is off (default), copying the exact same content updates its **last copied** timestamp and increments its copy counter instead of creating duplicate rows. Deduplication uses a versioned BLAKE3 hash preserving Unicode, whitespace, and case.

---

## 4. Search, Regex & Filtering

Focus the search bar anytime with `Ctrl + F`.

- **Instant Literal Search:** Powered by SQLite **FTS5** with exact substring fallback (`0.86 ms` warm p95 measured on 100,000 items).
- **Match Case (`Aa`):** Toggle case-sensitive matching.
- **Regex Mode (`.*`):** Run safe, bounded Rust regular expressions (max 256-character pattern, scanned across up to 25,000 recent items). Invalid syntax shows an inline error beneath the search box without clearing your previous valid results.
  - Examples: `^https://`, `invoice-[0-9]+`, `TODO|FIXME`
- **Combined Filters:** Filter by **Type** chips (`All types`, `Text`, `Code`, `Link`, `Image`, `File ref`), **Collection**, or **Sort** (`Newest first`, `Oldest first`, `Recently used`, `Most used`). Click **Reset** to clear all active filters.

---

## 5. Quick Paste Overlay

Press `Ctrl + Shift + Space` from any application to open **Quick Paste** above your current work:

- **Tabs:** Switch between **Recent**, **Pinned**, and **Favorites**.
- **Format chips:** Quickly narrow to `All`, `Code`, `Link`, or `Image`.
- **Regex toggle (`.*`):** Filter results with regular expressions right inside the overlay.
- **Draggable & Expandable:** Drag the overlay by its top header bar. Click the **expand (`↗`)** icon in the top-right corner to jump straight to the full ClipVault window.
- **Paste execution:** Pressing `Enter` or `Alt + 1–9` hides Quick Paste, copies the item, restores focus to your previous window, and dispatches `Ctrl+V`. If a target window is elevated/protected and blocks synthetic paste, ClipVault keeps the item on your clipboard and shows a manual-paste notice.

---

## 6. Pins, Favorites, Collections & Tags

- **Pins:** Protect important items from automatic age and item-count cleanup. (You can still deliberately delete a pinned item.)
- **Favorites:** Quick-access star view. Favorites are *not* exempt from routine cleanup unless also pinned.
- **Collections:** Create named collections right in the left sidebar (e.g., *Work*, *Personal*, *Deploy*), assign items via toggle chips in the **Item Inspector**, and click a collection to filter History. Deleting a collection removes the grouping only—**your clipboard items remain safe**.
- **Tags:** Add or remove lowercase tags on any item in the **Item Inspector**.

---

## 7. Reusable Snippets & Template Variables

Open **Snippets** in the sidebar to create editable, reusable templates completely separate from captured clipboard history.

1. Click **New**, enter a **Title**, optional comma-separated **Tags**, and a **Template body**.
2. Add placeholders using double curly braces, for example:
   ```text
   Hi {{name}},

   Here is the status update for {{project}}.
   ```
3. ClipVault automatically detects every `{{variable}}` and renders input fields below the editor.
4. Fill in values and click **Copy rendered snippet**—the original template stays unchanged.

---

## 8. Non-Destructive Transforms

For any non-sensitive text, code, or link item, the **Item Inspector** provides one-click **Transform** buttons that copy the transformed result without modifying your stored original:

- **Trim** — Remove leading and trailing whitespace
- **UPPER** — Convert to uppercase
- **lower** — Convert to lowercase
- **Format JSON** — Pretty-print valid JSON
- **Clean URL** — Strip tracking parameters (`utm_*`, `fbclid`, `gclid`, `msclkid`, `mc_cid`, `mc_eid`, `ref_src`) while keeping the rest of the URL and `#fragment` intact

---

## 9. Privacy, Security & Encryption

ClipVault is built to keep your clipboard private by default:

| Protection Layer | Implementation |
| --- | --- |
| **Database & FTS5** | **SQLCipher** (statically linked OpenSSL 4.1.0), `PRAGMA temp_store = MEMORY`, fail-closed on missing cipher or invalid key. |
| **Key Protection** | 256-bit OS CSPRNG root key protected with **Windows user-scoped DPAPI** (never machine-wide scope); HKDF-SHA-256 separates database and object keys. |
| **Image Attachments** | Per-object **AES-256-GCM (`CVE1`)** envelopes with unique 96-bit nonces and authenticated AAD. |
| **Portable Backups** | Mandatory **`age` passphrase-encrypted** archives (`.cvbak.age`); plaintext backup export is disabled. |
| **Capture Safeguards** | Explicit consent, **Private mode**, **Pause/Resume**, OS confidential clipboard flags (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`), per-app exclusions, **Strict exclusion mode**, and best-effort credential detection. |
| **Vault Lock** | Click **Lock** in the bottom status bar (or **Lock Vault** in the tray) to pause capture, clear active key handles from memory, and hide all previews behind a lock screen. |

> **Honest Limits**  
> ClipVault cannot block malware running inside your unlocked Windows user session, Windows Clipboard History, screenshots, or swap/hibernation files. Locking ClipVault pauses capture and hides previews, but does not clear content already placed on the system clipboard by another app.

---

## 10. Storage, Retention, Trash & Encrypted Backups

### Default Retention Limits (Configurable in **Settings → Storage & Retention**)
- **Retention age:** 30 days *(unpinned items only)*
- **Max unpinned items:** 10,000
- **Storage quota:** 1 GB
- **Per-item caps:** 2 MB text / 25 MB PNG image
- **Trash expiry:** 7 days

### Encrypted Backups (`.cvbak.age`)
1. Go to **Settings → Backup & Restore**.
2. Enter a **backup passphrase** (minimum 8 characters—cleared from memory immediately after use).
3. Click **Export encrypted backup…** and choose a local destination.
4. To restore, enter the passphrase and click **Restore encrypted backup…**. Wrong passphrases or tampered archives are rejected safely.

### Full Data Reset
In **Settings → Backup & Restore → Danger zone**, **Reset all local data…** requires explicit confirmation and removes local history, trash, exclusions, and resets settings. Separately exported `.cvbak.age` backups are never deleted automatically.

---

## 11. Keyboard Shortcuts Reference

| Shortcut | Scope | Action |
| --- | --- | --- |
| `Ctrl + Shift + Space` | Global | Open / close **Quick Paste** |
| `Ctrl + Shift + H` | Global | Open full **History** window |
| `Ctrl + Shift + X` | Global | Pause / resume clipboard monitoring |
| `Ctrl + F` | Main window | Focus search box |
| `↑` / `↓` | Quick Paste | Move selection |
| `Enter` | Quick Paste | Paste selected item |
| `Alt + 1–9` | Quick Paste | Paste numbered visible item |
| `Esc` | Quick Paste | Clear search, or close overlay |

---

## 12. Troubleshooting & FAQ

**Why didn't a copied image file from File Explorer appear under *Images*?**  
It *does* appear under **Images** as well as **Files** starting in v0.1.0, as a lightweight path reference with a safe preview thumbnail (≤ 15 MB). If you want actual pixels copied into the vault, use `Win + Shift + S` or right-click → **Copy image** in a browser.

**Why didn't a sensitive password or API key get saved?**  
ClipVault intentionally skips items flagged as confidential by the OS/password manager, items copied from excluded apps, and text matching common token/private-key patterns when **Skip likely credentials** is enabled.

**Where is my data stored?**  
Under your Windows user profile at `%LOCALAPPDATA%\clipvault\ClipVault\data\`, encrypted with SQLCipher and DPAPI.

**Can I recover an encrypted `.cvbak.age` backup without the passphrase?**  
No. ClipVault has no cloud account, recovery server, or backdoor. Store your backup passphrase safely.

**Why didn't auto-paste insert into an elevated (Administrator) app?**  
Windows blocks synthetic `Ctrl+V` input into higher-privilege windows. ClipVault leaves the item safely copied on your clipboard so you can press `Ctrl+V` manually.

---

## Support ClipVault

If you find ClipVault useful and want to support ongoing development:

- ☕ [Buy Me a Coffee](https://buymeacoffee.com/akshaytare)
