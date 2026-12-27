use crate::core::error::{CoreError, CoreResult};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fmt;
use zeroize::{Zeroize, Zeroizing};

pub const KEY_LEN: usize = 32;
pub const NONCE_LEN: usize = 12;
pub const SALT_LEN: usize = 16;

// Starting Argon2id profile from CLIPVAULT_SECURITY_ARCHITECTURE.md (64 MiB, 3 passes, 4 lanes)
pub const DEFAULT_ARGON2_M_COST_KIB: u32 = 65_536;
pub const DEFAULT_ARGON2_T_COST: u32 = 3;
pub const DEFAULT_ARGON2_P_COST: u32 = 4;

// Strict upper bounds enforced before derivation on untrusted bootstrap input
const MAX_ARGON2_M_COST_KIB: u32 = 262_144; // 256 MiB
const MAX_ARGON2_T_COST: u32 = 16;
const MAX_ARGON2_P_COST: u32 = 16;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KdfParams {
    pub algorithm: String,
    pub version: u32,
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

impl Default for KdfParams {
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
/// Never derives Display/Debug that reveals key bytes.
#[derive(Zeroize)]
#[zeroize(drop)]
pub struct VaultKeys {
    root_key: [u8; KEY_LEN],
    db_key: [u8; KEY_LEN],
    object_key: [u8; KEY_LEN],
}

impl fmt::Debug for VaultKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultKeys")
            .field("root_key", &"[REDACTED]")
            .field("db_key", &"[REDACTED]")
            .field("object_key", &"[REDACTED]")
            .finish()
    }
}

impl VaultKeys {
    pub fn generate(vault_id: &str) -> CoreResult<Self> {
        let mut root = [0u8; KEY_LEN];
        getrandom::getrandom(&mut root)
            .map_err(|_| CoreError::Storage("OS random source failed.".into()))?;
        let keys = Self::from_root(root, vault_id)?;
        root.zeroize();
        Ok(keys)
    }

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

    pub fn root_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.root_key
    }

    pub fn db_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.db_key
    }

    pub fn object_key_bytes(&self) -> &[u8; KEY_LEN] {
        &self.object_key
    }

    /// Derives an independent 256-bit key for one immutable object encryption instance.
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

pub fn random_bytes<const N: usize>() -> CoreResult<[u8; N]> {
    let mut buf = [0u8; N];
    getrandom::getrandom(&mut buf)
        .map_err(|_| CoreError::Storage("OS random source failed.".into()))?;
    Ok(buf)
}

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

pub fn unwrap_root_key(
    wrapped: &[u8],
    kek: &[u8; KEY_LEN],
    nonce_bytes: &[u8; NONCE_LEN],
    aad: &[u8],
) -> CoreResult<Zeroizing<[u8; KEY_LEN]>> {
    let cipher = Aes256Gcm::new_from_slice(kek)
        .map_err(|_| CoreError::Storage("Failed to initialize key unwrapper.".into()))?;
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
