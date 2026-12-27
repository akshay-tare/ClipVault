# ClipVault — Security Architecture and Encryption Specification

**Version:** 1.0  
**Status:** Proposed engineering baseline for implementation; release requires validation  
**Date:** 27 December 2026  
**Targets:** Windows, macOS, Linux (X11 and Wayland)  
**Audience:** Developers, architects, security reviewers, QA, and AI coding agents

## 1. Decision and precedence

Encryption is a **P0 mandatory foundation**, not a P1 enhancement. Implement it before the first persistent clipboard capture. This specification supersedes conflicting security priorities in the existing PRD (CV-23, CV-25), Developer Engineering Specification (sections 1, 9, 10, 12), and CLIPVAULT_PROJECT_STRUCTURE.md. All other scope and architectural boundaries remain unchanged.

For implementation purposes, treat the following as mandatory acceptance criteria:

- All persisted clipboard content, previews, source metadata, pins, snippets, search indexes, attachments, thumbnails, and private settings are encrypted at rest by default.
- No user-facing switch permits plaintext history storage. No silent plaintext fallback, including on Linux.
- Capture, storage, search, paste, lock, backup, and restore are local; no account, telemetry, cloud service, remote keys, or network-based recovery.
- Encrypted backups are the only supported backup format. Explicit user copying/pasting or exporting content outside the vault is a separate action with clear consequences.
- Provide OS-protected automatic unlock by default where supported; offer optional passphrase-protected cryptographic unlock without requiring a password each launch in the default mode.
- Pause capture while locked, and skip changes observed before or during a locked/private/paused interval. Never backfill excluded content.
- Fail closed when a key or storage operation fails. Never delete existing content or initialize a new database automatically to recover from a key error.

## 2. Threat model and limits

| Threat | Required control |
| --- | --- |
| Stolen database, copied application directory, or backup | Encryption and authenticated integrity; keys stored separately from ciphertext or wrapped securely |
| Accidental secret capture | Explicit monitoring consent, exclusions, confidential clipboard signals, best-effort local detection |
| Renderer compromise and malformed clipboard content | Narrow IPC, validated requests, CSP, no executable previews, bounded parsers |
| Wrong-target paste | Explicit selection, verified target and focus, manual-paste fallback |
| Tampered backup, attachment or key envelope | Authentication, bounded input, validation and recoverable restore |
| Other OS accounts accessing app data | User-scoped filesystem permissions and user-scoped key protection |
| Locked vault accessed through stale UI, worker or IPC | Native lock state, generation checks, teardown and denial of retrieval |

Non-goals: protection from malware with equivalent access to an already unlocked OS user/session, kernel-level attackers, physical RAM inspection, or malicious OS components. The system clipboard and destination application remain outside ClipVault's vault; OS clipboard history, sync, swap, hibernation, crash dumps, screenshots and external backups may expose data. Minimize exposure but do not claim to control them. Locking does not guarantee forensic erasure or revoke content already pasted/copied elsewhere. State these limits in settings and documentation.

## 3. Architecture and dependencies

Retain the existing Tauri 2 + React/TypeScript + Rust modular desktop architecture and SQLite interfaces. Replace the unencrypted SQLite build with a verified SQLCipher-enabled build through rusqlite. The native Rust core is the sole authority for keys, storage, authorization, capture and paste.

| Component | Implementation decision |
| --- | --- |
| Database | SQLCipher (authenticated encrypted database pages), with SQLite FTS5 enabled and validated |
| Attachment files | AES-256-GCM via a maintained, reviewed cryptographic library; authenticated context and unique nonce/key pairing |
| Key generation | OS CSPRNG; 256-bit random vault root key |
| Key derivation | HKDF-SHA-256 with explicit distinct purpose labels; Argon2id for optional vault passphrase |
| OS key provider | Windows user-scoped DPAPI; macOS Keychain; Linux Secret Service or an explicitly configured passphrase-only vault |
| Backup | Maintained age passphrase-encryption implementation, streaming authenticated encryption and its standard scrypt KDF |
| Secret management | Rust secret-containing types with redacted Debug, best-effort zeroization and minimal copies |
| UI | Only safe status and authorized content via typed IPC; no raw key access |

Select and pin concrete crate versions, SQLCipher crypto provider and build features only after native platform spikes, license review and security review. Validate that the final installer actually links SQLCipher, not plain SQLite. No proprietary crypto primitives or hand-rolled cipher implementations. A versioned application file envelope may use reviewed cryptographic libraries under a documented, tested format; do not invent a cipher or MAC. The backup format uses age's own standard KDF rather than substituting Argon2id into it.

### 3.1 Native module placement

Retain the established repository paths; promote the existing encryption module from P1 to P0. Adapt exact filenames to the existing tree rather than duplicating abstractions.

```text
src-tauri/src/
  core/                  # Security policy, vault lifecycle and use cases
  ports/                 # Key provider, vault/storage and platform interfaces
  platform/              # Windows DPAPI, macOS Keychain, Linux Secret Service
  storage/
    encryption/          # Key hierarchy, envelope codec, encrypted object store
    database/            # SQLCipher open, migrations, FTS, checked connections
  commands/              # Typed IPC and authorization
  contracts/             # Safe DTOs, errors and status
  workers/               # Capture, database, indexing, backup lifecycle
src/
  features/              # Settings, unlock, history and quick paste
  shared/ipc/            # Typed calls and safe events
```

Dependencies flow from commands to core use cases to ports. Native/storage adapters implement the ports. Only the native vault lifecycle service can release key handles to storage adapters. Never expose keys, arbitrary SQL, arbitrary paths, unrestricted file reads or generic decryption from IPC.

## 4. Key hierarchy and provisioning

1. Create a random vault ID and a 32-byte root key using the OS CSPRNG. Abort on random-source failure.
2. Derive separate 32-byte database and object-encryption key material with HKDF-SHA-256, using a versioned context and vault ID. Keep derivation domains independent; never use search/dedup hashes as encryption keys.
3. In OS-protected mode, store the root key in the platform key provider (or a user-scoped DPAPI ciphertext blob). Do not write raw keys to disk.
4. In passphrase mode, derive a 32-byte key-encryption key using Argon2id with a fresh random salt of at least 16 bytes. Starting parameter profile: 64 MiB memory, 3 passes, 4 lanes, calibrated and validated on supported hardware. Persist the KDF version, parameters and salt; enforce upper bounds before derivation on untrusted input.
5. Wrap the root key using AES-256-GCM with a fresh random 96-bit nonce, full 128-bit tag and authenticated version/vault identity/purpose/algorithm/KDF parameters. A wrong password or damaged envelope is an authentication failure; never reveal which ciphertext fields were valid.
6. Password mode must not retain an independently usable OS-only root-key wrapper. Otherwise it is merely a UI lock and may be bypassed without the passphrase. Validate absence of the old key material before confirming the mode switch.
7. Password changes rewrap the root key using a new salt and nonce; they are not a complete data-key rotation. Implement complete rotation as a separately reviewed staged migration if needed. Never reuse a GCM nonce with the same key.

Store only nonsecret bootstrap information (format version, random vault ID, unlock mode, opaque provider reference, wrapped key, salt, nonce and KDF parameters) outside the encrypted database. No clipboard-derived names, source metadata, passwords, snippets or plaintext keys in the bootstrap file.

Use an atomic, recoverable provisioning and key-transition protocol: stage and verify new wrappers, record transition state without plaintext secrets, confirm ability to unlock, revoke obsolete wrappers, then publish completion. On interrupted transitions resume or require explicitly authorized recovery; no hidden unlock bypass. Explain that previously copied wrappers and historical ciphertext may remain usable by someone holding the old credentials. Test mode changes and interruption at every step.

## 5. Platform key providers

| Platform | Default protection | Failure policy |
| --- | --- | --- |
| Windows | User-scoped DPAPI; protect and unprotect root key in Rust. Never use machine-wide scope. Store protected blob under restricted app-data ACL. | Wrong account/machine, denied or corrupt blob: lock and show recovery instructions. |
| macOS | Keychain item scoped to the app/user; stable lookup identity and least-privilege keychain access; exclude synchronization. | Denial or locked keychain: prompt only as appropriate, remain locked until successful. |
| Linux | Secret Service via a supported desktop keyring, using a protected session, stable item identity and appropriate user prompts. | Service absent, denied or locked: remain locked. Offer explicit passphrase-only setup for new vaults; never overwrite an existing inaccessible vault. |

No plaintext provider, dummy production provider, hardcoded key, predictable fallback key or environment-variable key. Mock keys/providers are permitted only under test configuration with synthetic content. OS mode is convenient account-bound encryption, not an independent password boundary. Validate behavior after OS updates, credential changes, account switch, suspend/resume and reinstall.

## 6. Database and search protection

- Bundle the validated SQLCipher-enabled library for all supported targets. Verify cipher availability before any schema creation or write. Every open/read/write connection must apply the correct key before accessing schema or data; validate the encrypted schema and required cipher settings.
- Use SQLCipher's supported raw-key interface with the derived random database key. Avoid putting keys into query logs, error messages, tracing, shell arguments, environment variables or crash diagnostics.
- Use versioned migrations, foreign keys, bounded busy timeouts, one serialized writer and bounded readers. Keep FTS5 tables in the same encrypted database. No external plaintext search/cache/index service.
- Use supported WAL mode only after verifying encrypted WAL page contents with the packaged build. Configure memory-only temporary stores at build/runtime as required by SQLCipher; test temporary sorts, FTS rebuilds, migrations and backup paths for plaintext leakage.
- Shared-memory (SHM) is coordination metadata, not a second encrypted content database. Do not promise byte-for-byte encryption of SHM; verify it contains no private payloads or metadata, restrict permissions and account for side files during maintenance. File sizes and access patterns may remain observable.
- Restrict app data directory/files, including side files, staging and backup temp locations, to the user (Unix directories 0700 and files 0600 where appropriate; restrictive Windows ACLs).
- Deduplication hashes, FTS tokens and previews remain inside protected storage; do not use content hashes as clear filenames.
- For pre-release plaintext test databases, use synthetic fixtures only. If a real legacy plaintext vault exists in a future migration scenario, require an explicit encrypted migration with verification and report limitations of removing old copies. Never silently keep a plaintext rollback copy.

## 7. Attachments and thumbnails

Use opaque random filenames under vault-owned directories. For each immutable encryption instance, generate a fresh random object-encryption ID and derive an object-specific AES-256 key via HKDF from object key material, vault ID and encryption instance ID. Use a fresh 96-bit random nonce and a 128-bit authentication tag. Authenticate the envelope version, vault/object identity and purpose as additional data. Never reuse the key/nonce pairing, including during retries or rewrites.

Bound objects by the existing limits (initial proposal 25 MB images, plus decoded pixel limits). Encrypt bytes in bounded memory before writing; do not persist a plaintext source or thumbnail. Authenticate before parsing/rendering. Large streaming content, if added later, requires a reviewed streaming AEAD construction rather than an improvised chunk protocol.

For writes, stage ciphertext only, validate and atomically finalize, then commit database references with recoverable ordering. On deletion or interrupted writes, reconcile encrypted orphans safely. Verify attachment references and reject path traversal and symlink escape. File lists are references to user files; do not silently copy those files. Do not create plaintext preview files for renderer consumption.

## 8. Vault state machine, locking and UI

Native states: `uninitialized`, `locked`, `unlocking`, `unlocked`, `locking`, `maintenance`, `error_locked`.

- First launch: explain local monitoring and encryption, request consent, configure key protection and provision storage; start capture only after successful initialization.
- OS-protected mode: unlock using the OS provider when appropriate. Manual app locking is a convenience/privacy boundary; do not claim cryptographic authentication independent of the OS. Explicit unlock action or available OS reauthentication is required after manual lock.
- Passphrase mode: require passphrase after application restart or lock. No cached bypass, no password hint containing sensitive data. Offer accessible passphrase input, reveal toggle and bounded retry delays; no automatic destructive wipe.
- Offer manual lock via settings/tray and configurable inactivity timeout (proposed default 5 minutes when enabled); lock on OS session lock and suspend where reliable. Enforce lock before resuming sensitive operations.
- Lock: atomically deny new retrieval/paste/capture and invalidate session generation; cancel or safely settle in-flight work; confirm committed writes or discard pending material; close all keyed DB connections and clear cached key handles; clear all renderer content, selection, previous search, object URLs, thumbnails and quick-paste overlays. Return locked status only after teardown completes. If teardown fails, remain inaccessible and report an error, rather than quietly unlocking.
- While locked: no history, title, pin count with private context, snippets, search results, preview, export, restore or paste; capture is paused. Discard pending and stale events. Reopen authenticated connections only after successful unlock; establish a new monitoring baseline instead of capturing old clipboard content.
- Lock does not automatically clear the OS clipboard (which may belong to another application). Explain this clearly; an explicit user-requested clear action may be offered.
- Best-effort memory hygiene: clear native buffers and keys when possible, minimize plaintext lifetime, disable sensitive crash artifacts where possible, no persistent renderer state. JS/WebView allocations and OS memory cannot be guaranteed to be wiped.

## 9. IPC and renderer trust boundary

Use Tauri capabilities restricted by window role, strict CSP with bundled resources, no remote scripts, no arbitrary shell/filesystem access. Validate all DTOs in Rust; authorize every command against native vault state, current generation, window role, and operation intent. Check generation again before returning results or dispatching paste. Events carry only state/revision identifiers, never payloads.

| Command | Contract |
| --- | --- |
| vault_status | Safe state, configured protection mode, capability/error code; never key or plaintext content |
| vault_initialize | Explicit setup from trusted settings window; consent, selected protection mode |
| vault_unlock | Explicit OS-provider or passphrase request from dedicated trusted unlock surface |
| vault_lock | Explicit action; revoke access and return effective state |
| vault_change_protection | Authenticated current mode, requested mode and applicable passphrase; verified transition |
| vault_change_passphrase | Current and new passphrase, only in passphrase mode; verify and rewrap |
| backup_export / backup_inspect / backup_restore | Authorized unlocked operations; bounded inputs, explicit user-selected local path and passphrase, safe progress |
| vault_reset | Explicit destructive confirmation; exclusive maintenance; no implicit reset |

Do not return or broadcast passphrases. Passphrase input is necessarily visible to the trusted unlock WebView during entry; keep it out of Redux, events, analytics, local storage, error traces and browser persistence; clear form buffers on completion and minimize copying. Scope password-related commands to trusted windows. Do not claim JS memory zeroization. All existing history/search/paste commands must return `VaultLocked` or equivalent safe error while locked.

## 10. Capture privacy and safe paste

- Require affirmative monitoring consent, visible tray status, pause/private mode, application exclusions, supported confidential clipboard flags and best-effort detection of common sensitive text. No promise of perfect password detection.
- Gate capture before reading when source/flags are known; in strict exclusion mode skip unknown sources. Re-check status and generation before persistence. Excluded data must not enter logs, previews, breadcrumbs, temp files, search indexes or retry queues.
- Classify and size-limit untrusted content; escape text and use safe previews. Do not execute scripts, commands, pasted HTML, URLs or downloaded resources.
- Verify target identity/focus before paste dispatch. Only explicit user selection triggers it. If unsupported, denied or uncertain, provide copy-ready/manual-paste behavior. Never claim insertion if only dispatch is known.
- Confirmed self-originated writes may be ignored for history, but never suppress unrelated external changes indefinitely.

## 11. Backup, restore and recovery

- Portable backups must be password-encrypted, even for an OS-protected vault. Use a maintained implementation of the standard age passphrase format; its scrypt KDF is intrinsic to that format. Require a separate user-entered, strong backup passphrase. No plaintext-backup option and no dependence on the exporting machine's keyring.
- Serialize a versioned canonical snapshot (records, attachments, search-relevant metadata and selected settings) through authenticated encryption directly to a temporary ciphertext file; never materialize a plaintext archive/database. Keep sensitive manifest fields inside encryption. Use a validated consistent snapshot and coordinate attachment lifetimes.
- Verify completed ciphertext is readable with the provided passphrase and valid before publishing with atomic replacement. No silent overwrite of unrelated files.
- Restore parses a bounded authenticated stream. Validate format/schema, counts, byte/pixel limits, IDs, relationships, duplicate entries, path safety and integrity. Do not publish or consume unauthenticated final content; discard staging if any authentication/validation fails.
- Stage imports in a new encrypted database/object generation using destination vault keys, with no plaintext temp files. Preview conflict counts, require confirmation for replace, and use a recoverable atomic switch. For merge, preserve existing pins/preferences by explicit policy and calculate dedup identity in the destination. Do not import the source root key or OS credential wrapper.
- On lost key/password, preserve existing ciphertext, explain recovery options and allow restore from an independently encrypted backup if the backup passphrase is available. No universal master key, secret recovery server, password recovery email or backdoor.
- Reset requires explicit confirmation, quiesces services, removes vault records, side files, attachments and OS key entries where possible. Never delete separately exported backups automatically. Do not promise forensic erasure on SSDs or in OS backups.

## 12. Logging, offline behavior and release governance

Log only safe event codes, sanitized operational status, non-content counters and performance timing. No clipboard text, search regex, source identities, path values derived from content, key material, passphrases, SQL bind parameters, decrypted buffers or sensitive exception dumps. Avoid content-bearing telemetry and remote crash uploads entirely.

Bundle assets and crypto dependencies. Run core behavior with all networking blocked. Pin lockfiles and toolchains, generate dependency inventory/SBOM, scan advisories, review crypto library and SQLCipher licensing, sign/notarize packages as appropriate, and verify packaged crypto functionality on clean installations.

## 13. Implementation sequence and acceptance gates

| Milestone | Exit criteria |
| --- | --- |
| S1 — Native spikes | SQLCipher + FTS5 and OS providers work on supported Windows/macOS/Linux configurations; Linux passphrase-only path validated |
| S2 — Vault foundation | Provision, authenticated open, key lifecycle, encrypted database/attachments, fail-closed errors and migration tests |
| S3 — Secure workflows | State-gated capture, search, quick paste, lock, exclusions and native/renderer generation invalidation |
| S4 — Backup and recovery | Authenticated portable backup, wrong password/corruption handling, atomic import, reset and recovery documentation |
| S5 — Hardening and release | Packaged builds pass security tests, offline tests, performance gates and documented supported OS matrix |

Mandatory tests using synthetic sentinel content only:

- Scan all app-owned persistent files, logs, temp files, database WAL/SHM, migrations, FTS data, previews and backups for known test plaintext. Combine scanning with actual wrong-key database-open tests, valid-key recovery and package/linkage checks; canary scanning alone is insufficient proof of encryption.
- Test incorrect passwords/keys, random-source failure, unavailable provider, provider lock, corruption, modified envelope headers/tags, wrong object identity and malformed/oversized KDF parameters.
- Test authenticated encryption with standard known-answer vectors where applicable; ensure fresh key/nonce usage across retries and concurrent objects. Use test-only determinism.
- Test lock during capture, search, paste, thumbnail, migration and backup; deny stale IPC results and verify all windows hide content. Test OS lock, suspend/resume, restart and keyring denial.
- Verify no fallback to plain SQLite, no private content in unencrypted backups, no unauthorized decryption command, and no plaintext staging after interrupted restore or disk-full errors.
- Test password change and OS/passphrase mode transitions at each crash boundary; verify old bypass wrapper is absent when transition completes.
- Test recovery with portable backup between distinct OS installations, wrong passphrase, corrupt archive, traversal, decompression bombs and rollback. Verify preservation of existing vault after failure.
- Test user-scoped permissions, no network, capability denial, CSP, redacted logs, cancellation, and safe paste.
- Benchmark encryption overhead on all supported targets, including 100,000 text entries, startup, search, warm Quick Paste, retention and backup. Retain engineering-spec latency goals as targets, not claims; publish measured results.

**Release blockers:** plaintext clipboard persistence; unavailable encryption provider with silent fallback; bypassable passphrase mode; locked content exposure; unsafe paste; inability to recover committed data after tested interruption; unencrypted backup; critical crypto/dependency defects; unverified installer crypto build. No public release until resolved.

## 14. Decisions and documentation updates

This file records the P0 override. When working in the actual repository, align:

- PRD CV-23: mandatory encryption, optional passphrase protection, lock and clear recovery limitations.
- PRD CV-25: encrypted backups mandatory in P0.
- Developer Engineering Specification: replace P1 encryption references; add key/provider, state and encrypted-storage release gates.
- CLIPVAULT_PROJECT_STRUCTURE.md: promote encryption module and security implementation to initial foundation; remove encryption priority from open decisions.
- UI/UX: add first-run security setup, protection-mode settings, lock/unlock, key-provider failure and backup password screens. Never show claims unsupported by tested capabilities.

Still to validate: exact dependency versions/build flags, platform support matrix, crypto-library license/distribution requirements, OS authentication support, measured performance and security review. This is an implementation specification, not a claim that encryption has already been implemented or audited. The original documents have not been edited by creation of this standalone file.

## 15. Primary implementation references

- SQLCipher security design, database journals and temporary storage: https://www.zetetic.net/sqlcipher/design/
- Microsoft DPAPI user scope and API behavior: https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata
- Apple Keychain Services: https://developer.apple.com/documentation/security/keychain-services
- Freedesktop Secret Service locking/unlocking: https://specifications.freedesktop.org/secret-service/latest/unlocking.html
- Argon2id specification: https://www.rfc-editor.org/rfc/rfc9106
- age encrypted file format: https://age-encryption.org/v1
- Tauri security: https://v2.tauri.app/security/
- NIST AES-GCM guidance: https://csrc.nist.gov/pubs/sp/800/38/d/final
- HKDF: https://www.rfc-editor.org/rfc/rfc5869

