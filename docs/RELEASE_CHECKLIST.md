# ClipVault v0.1.0 — Clean-Machine Release Checklist

- [ ] Verify SHA-256 checksums against `SHA256SUMS.txt`.
- [ ] Install `ClipVault_0.1.0_x64-setup.exe` (or `.msi`) on a clean Windows 10/11 machine with networking disabled.
- [ ] Confirm first-run consent screen appears with monitoring off until accepted.
- [ ] Copy plain text, URL, email, code snippet, screenshot (`Win+Shift+S`), browser image, and File Explorer image file (`Ctrl+C`).
- [ ] Confirm browser image captures under **Images**, and File Explorer image shows under both **Files** and **Images** with the path-reference notice.
- [ ] Test literal search, case-sensitive search (`Aa`), and regex mode (`.*`, e.g. `^https://`).
- [ ] Test Quick Paste (`Ctrl+Shift+Space`), header dragging, expand-to-full-window button, `Alt+1–9`, `Enter` paste, and `Esc` dismiss.
- [ ] Test system tray left-click (opens full window), right-click menu (**Open ClipVault**), pause/resume, Private mode, and **Lock Vault**.
- [ ] Export an encrypted `.cvbak.age` backup, verify wrong passphrase is rejected, then restore with the valid passphrase.
- [ ] Confirm uninstall removes binaries cleanly (and document user-data removal location `%LOCALAPPDATA%\clipvault`).
- [ ] *(Before public launch)* Configure Windows code-signing certificate in `.github/workflows/release.yml` and update landing page download URLs.
