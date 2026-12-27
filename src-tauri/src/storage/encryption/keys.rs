//! Cryptographic key derivation, wrapping, and zeroizing key storage for ClipVault.
//!
//! Implements the vault key hierarchy:
//! - A random 256-bit `root_key` generated via OS entropy (`getrandom`).
//! - Domain-separated `db_key` and `object_key` derived from `root_key` using
//!   HKDF-SHA256 salted with the `vault_id`.
//! - Per-object instance keys derived from `object_key` and `object_id` so each
//!   immutable blob is encrypted under a unique key.
//! - Passphrase-based key-encryption keys (KEK) derived with Argon2id, bounded
//!   to prevent DoS from untrusted manifest parameters.

use crate::core::error::{CoreError, CoreResult};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fmt;
use zeroize::{Zeroize, Zeroizing};

/// Length in bytes of AES-256 and HMAC/HKDF-derived vault keys (256 bits).
pub const KEY_LEN: usize = 32;
/// Length in bytes of AES-256-GCM nonces (96 bits).
pub const NONCE_LEN: usize = 12;
/// Minimum/default length in bytes of Argon2id salts (128 bits).
pub const SALT_LEN: usize = 16;

// Starting Argon2id profile from CLIPVAULT_SECURITY_ARCHITECTURE.md (64 MiB, 3 passes, 4 lanes).
/// Default Argon2id memory cost in KiB (64 MiB).
pub const DEFAULT_ARGON2_M_COST_KIB: u32 = 65_536;
/// Default Argon2id iteration (time) cost.
pub const DEFAULT_ARGON2_T_COST: u32 = 3;
/// Default Argon2id parallelism (lane count).
pub const DEFAULT_ARGON2_P_COST: u32 = 4;

// Strict upper bounds enforced before derivation on untrusted bootstrap input
// to prevent crafted manifests from triggering excessive memory or CPU usage.
/// Maximum accepted Argon2id memory cost in KiB (256 MiB).
const MAX_ARGON2_M_COST_KIB: u32 = 262_144; // 256 MiB
/// Maximum accepted Argon2id iteration count.
const MAX_ARGON2_T_COST: u32 = 16;
/// Maximum accepted Argon2id parallelism factor.
const MAX_ARGON2_P_COST: u32 = 16;

/// Serializable Argon2id cost parameters stored in the vault bootstrap manifest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KdfParams {
    /// KDF algorithm identifier; currently only `"argon2id"` is accepted.
    pub algorithm: String,
    /// Argon2 format version number (19 corresponds to `0x13`).
    pub version: u32,
    /// Memory cost in KiB (m_cost).
    pub m_cost_kib: u32,
    /// Iteration / time cost (t_cost).
    pub t_cost: u32,
    /// Degree of parallelism / lane count (p_cost).
    pub p_cost: u32,
}

impl Default for KdfParams {
    /// Returns ClipVault's recommended Argon2id v19 baseline profile.
    fn default() -> Self {
        Self {
            algorithm: "argon2id".to_string(),
            version: 19,
            m_cost_kib: DEFAULT_ARGON2_M_COST_KIB,
            t_cost: DEFAULT_ARGON2_T_COST,
            p_cost: DEFAULT_ARGON2_P_COST,
        }
    }
}

impl KdfParams {
    /// Validates KDF parameters against supported algorithms and safe upper bounds.
    ///
    /// # Errors
    /// Returns [`CoreError::InvalidInput`] if the algorithm is unsupported or any
    /// cost parameter is zero or exceeds its compiled safety cap.
    pub fn validate(&self) -> CoreResult<()> {
        if self.algorithm != "argon2id" {
            return Err(CoreError::InvalidInput("Unsupported KDF algorithm.".into()));
        }
        if self.m_cost_kib == 0 || self.m_cost_kib > MAX_ARGON2_M_COST_KIB {
            return Err(CoreError::InvalidInput(
                "Invalid KDF memory parameter.".into(),
            ));
        }
        if self.t_cost == 0 || self.t_cost > MAX_ARGON2_T_COST {
            return Err(CoreError::InvalidInput(
                "Invalid KDF iteration parameter.".into(),
            ));
        }
        if self.p_cost == 0 || self.p_cost > MAX_ARGON2_P_COST {
            return Err(CoreError::InvalidInput(
                "Invalid KDF parallelism parameter.".into(),
            ));
        }
        Ok(())
    }
}

/// Redacted, zeroizing container for the active vault root key and derived domain keys.
///
/// Key material is scrubbed from memory on drop via `#[zeroize(drop)]`. The
/// custom [`fmt::Debug`] implementation redacts all fields so secret bytes can
/// never leak into logs or panic messages.
#[derive(Zeroize)]
#[zeroize(drop)]
pub struct VaultKeys {
    /// Master 256-bit vault root key wrapped in the bootstrap manifest.
    root_key: [u8; KEY_LEN],
    /// HKDF-derived 256-bit key dedicated to encrypting the SQLite database.
    db_key: [u8; KEY_LEN],
    /// HKDF-derived 256-bit base key used to derive per-object encryption keys.
    object_key: [u8; KEY_LEN],
}

impl fmt::Debug for VaultKeys {
    /// Prints `[REDACTED]` for every key field to prevent accidental secret leakage.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultKeys")
            .field("root_key", &"[REDACTED]")
            .field("db_key", &"[REDACTED]")
            .field("object_key", &"[REDACTED]")
            .finish()
    }
}

impl VaultKeys {
    /// Generates a brand-new random root key and derives domain keys for `vault_id`.
    ///
    /// The temporary stack copy of `root` is explicitly zeroized immediately
    /// after constructing `VaultKeys`.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if the OS CSPRNG or HKDF expansion fails.
    pub fn generate(vault_id: &str) -> CoreResult<Self> {
        let mut root = [0u8; KEY_LEN];
        getrandom::getrandom(&mut root)
            .map_err(|_| CoreError::Storage("OS random source failed.".into()))?;
        let keys = Self::from_root(root, vault_id)?;
        // Scrub the local stack buffer after moving its value into VaultKeys.
        root.zeroize();
        Ok(keys)
    }

    /// Derives `db_key` and `object_key` from an existing `root_key` bound to `vault_id`.
    ///
    /// Uses distinct HKDF info strings (`clipvault-v1:database` and
    /// `clipvault-v1:object`) so compromise or misuse of one subkey domain does
    /// not expose the other.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if HKDF expansion fails.
    pub fn from_root(root_key: [u8; KEY_LEN], vault_id: &str) -> CoreResult<Self> {
        let hk = Hkdf::<Sha256>::new(Some(vault_id.as_bytes()), &root_key);
        let mut db_key = [0u8; KEY_LEN];
        let mut object_key = [0u8; KEY_LEN];
        hk.expand(b"clipvault-v1:database", &mut db_key)
            .map_err(|_| CoreError::Storage("HKDF database key derivation failed.".into()))?;
        hk.expand(b"clipvault-v1:object", &mut object_key)
            .map_err(|_| CoreError::Storage("HKDF object key derivation failed.".into()))?;
        Ok(Self {
            root_key,
            db_key,
            object_key,
        })
    }

    /// Returns a borrowed reference to the raw 256-bit vault root key.
    pub fn root_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.root_key
    }

    /// Returns a borrowed reference to the derived 256-bit database key.
    pub fn db_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.db_key
    }

    /// Returns a borrowed reference to the derived 256-bit object base key.
    pub fn object_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.object_key
    }

    /// Derives an independent 256-bit key for one immutable object encryption instance.
    ///
    /// Binds both `vault_id` (salt) and `object_id` (info) via HKDF-SHA256. The
    /// returned buffer is wrapped in [`Zeroizing`] so it is wiped when dropped.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if HKDF expansion fails.
    pub fn derive_object_instance_key(
        &self,
        vault_id: &str,
        object_id: &str,
    ) -> CoreResult<Zeroizing<[u8; KEY_LEN]>> {
        let hk = Hkdf::<Sha256>::new(Some(vault_id.as_bytes()), &self.object_key);
        let info = format!("clipvault-v1:object-instance:{object_id}");
        let mut out = Zeroizing::new([0u8; KEY_LEN]);
        hk.expand(info.as_bytes(), out.as_mut())
            .map_err(|_| CoreError::Storage("HKDF object instance derivation failed.".into()))?;
        Ok(out)
    }
}

/// Generates `N` cryptographically secure random bytes from the OS CSPRNG.
///
/// # Errors
/// Returns [`CoreError::Storage`] if `getrandom` fails.
pub fn random_bytes<const N: usize>() -> CoreResult<[u8; N]> {
    let mut buf = [0u8; N];
    getrandom::getrandom(&mut buf)
        .map_err(|_| CoreError::Storage("OS random source failed.".into()))?;
    Ok(buf)
}

/// Derives a 256-bit Key Encryption Key (KEK) from a user passphrase using Argon2id.
///
/// Validates `params` before allocating memory and requires a salt of at least
/// [`SALT_LEN`] bytes. The returned key is wrapped in [`Zeroizing`].
///
/// # Errors
/// Returns [`CoreError::InvalidInput`] for invalid KDF parameters or short salt,
/// or [`CoreError::Storage`] if Argon2id execution fails.
pub fn derive_passphrase_kek(
    passphrase: &str,
    salt: &[u8],
    params: &KdfParams,
) -> CoreResult<Zeroizing<[u8; KEY_LEN]>> {
    params.validate()?;
    if salt.len() < SALT_LEN {
        return Err(CoreError::InvalidInput("Invalid KDF salt length.".into()));
    }
    let argon_params = Params::new(
        params.m_cost_kib,
        params.t_cost,
        params.p_cost,
        Some(KEY_LEN),
    )
    .map_err(|_| CoreError::InvalidInput("Invalid Argon2id parameters.".into()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);
    let mut kek = Zeroizing::new([0u8; KEY_LEN]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, kek.as_mut())
        .map_err(|_| CoreError::Storage("Passphrase key derivation failed.".into()))?;
    Ok(kek)
}

/// Encrypts (wraps) `root_key` under `kek` using AES-256-GCM with associated data `aad`.
///
/// The `aad` authenticates manifest context (vault ID and KDF profile) so the
/// ciphertext cannot be transplanted across vaults or downgraded.
///
/// # Errors
/// Returns [`CoreError::Storage`] if cipher initialization or encryption fails.
pub fn wrap_root_key(
    root_key: &[u8; KEY_LEN],
    kek: &[u8; KEY_LEN],
    nonce_bytes: &[u8; NONCE_LEN],
    aad: &[u8],
) -> CoreResult<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(kek)
        .map_err(|_| CoreError::Storage("Failed to initialize key wrapper.".into()))?;
    cipher
        .encrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: root_key.as_slice(),
                aad,
            },
        )
        .map_err(|_| CoreError::Storage("Failed to wrap vault root key.".into()))
}

/// Decrypts (unwraps) and authenticates a wrapped vault root key using AES-256-GCM.
///
/// Decrypted plaintext is placed directly inside [`Zeroizing`] so intermediate
/// copies are wiped even if validation fails.
///
/// # Errors
/// Returns [`CoreError::PermissionRequired`] if the passphrase/KEK is wrong or
/// the ciphertext/AAD fails authentication, or [`CoreError::Storage`] if cipher
/// initialization fails or the unwrapped length does not equal [`KEY_LEN`].
pub fn unwrap_root_key(
    wrapped: &[u8],
    kek: &[u8; KEY_LEN],
    nonce_bytes: &[u8; NONCE_LEN],
    aad: &[u8],
) -> CoreResult<Zeroizing<[u8; KEY_LEN]>> {
    let cipher = Aes256Gcm::new_from_slice(kek)
        .map_err(|_| CoreError::Storage("Failed to initialize key unwrapper.".into()))?;
    // Wrap decrypted bytes in Zeroizing immediately so they are wiped on early return or drop.
    let plain = Zeroizing::new(
        cipher
            .decrypt(
                Nonce::from_slice(nonce_bytes),
                Payload { msg: wrapped, aad },
            )
            .map_err(|_| {
                CoreError::PermissionRequired(
                    "Invalid passphrase or corrupted vault envelope.".into(),
                )
            })?,
    );
    if plain.len() != KEY_LEN {
        return Err(CoreError::Storage("Wrapped key length mismatch.".into()));
    }
    let mut out = Zeroizing::new([0u8; KEY_LEN]);
    out.copy_from_slice(&plain);
    Ok(out)
}
