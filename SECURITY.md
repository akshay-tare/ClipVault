# Security Policy

## Cryptographic Design

- **Database & FTS5:** SQLCipher (`bundled-sqlcipher-vendored-openssl`, raw 256-bit key, `PRAGMA temp_store = MEMORY`, fail-closed on missing cipher or invalid key).
- **Root & domain keys:** 256-bit OS CSPRNG root key in zeroizing memory with redacted `Debug`; HKDF-SHA-256 domain separation (`database`, `object`, per-object instance).
- **Key protection:** Windows user-scoped DPAPI (`CryptProtectData` / `CryptUnprotectData`, never machine-wide scope). Argon2id (64 MiB, 3 passes, 4 lanes) + AES-256-GCM key wrapping primitive for passphrase mode.
- **Attachments:** Per-object AES-256-GCM (`CVE1`) with fresh 96-bit nonce, 128-bit tag, and authenticated AAD binding version, vault ID, object ID, and purpose.
- **Backups:** Standard `age` passphrase-encrypted format (scrypt KDF).

## Reporting a Vulnerability

Please report security issues privately through the repository's security advisory channel (or maintainer contact once published). Do not post sensitive clipboard contents, keys, or passphrases in public issues.
