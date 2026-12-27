# ClipVault Privacy Statement

ClipVault is a **100% local, offline desktop clipboard manager**.

- **No accounts, no cloud sync, no telemetry, no analytics.**
- **No app-initiated network requests** during normal operation.
- All clipboard history, previews, metadata, pins, collections, tags, snippets, and FTS5 search indexes are stored locally on your device inside a **SQLCipher-encrypted** database.
- Image attachments are stored locally inside **AES-256-GCM (`CVE1`)** encrypted envelopes with opaque filenames.
- File-reference copies (`CF_HDROP` from File Explorer) store **paths only** and never duplicate file bytes into the vault.
- Portable backups require **standard `age` passphrase encryption** (`.cvbak.age`); plaintext backup export is disabled.
- Logs and errors never include clipboard content, search patterns, passphrases, or key material.

## Known Limits

- ClipVault cannot prevent OS-level features (such as Windows Clipboard History, screenshots, hibernation/swap files, or malware running with your unlocked user session) from observing clipboard content.
- Locking ClipVault pauses capture and hides previews, but does not clear content already placed on the system clipboard by another application.
