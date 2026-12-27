//! Vault encryption and key-management layer for ClipVault.
//!
//! Organizes key derivation and zeroizing key containers ([`keys`]),
//! authenticated object envelopes ([`envelope`]), platform OS key protection
//! ([`dpapi`]), and the non-secret bootstrap manifest ([`bootstrap`]) that wraps
//! the vault root key on disk.

/// Non-secret vault bootstrap manifest for OS-protected and passphrase unlocking.
pub mod bootstrap;
/// Platform-scoped OS secret protection (Windows DPAPI; stub elsewhere).
pub mod dpapi;
/// Authenticated AES-256-GCM object encryption envelopes (`CVE1`).
pub mod envelope;
/// Argon2id KDF, HKDF domain separation, and zeroizing [`keys::VaultKeys`].
pub mod keys;
