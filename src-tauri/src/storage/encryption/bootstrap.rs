use crate::core::error::{CoreError, CoreResult};
use crate::storage::encryption::keys::{
    derive_passphrase_kek, random_bytes, unwrap_root_key, wrap_root_key, KdfParams, VaultKeys,
    KEY_LEN, NONCE_LEN, SALT_LEN,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const BOOTSTRAP_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProtectionMode {
    OsProtected,
    Passphrase,
}

/// Non-secret bootstrap manifest stored outside the encrypted database.
/// Never contains clipboard content, plaintext keys, passphrases, or source metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultBootstrap {
    pub format_version: u32,
    pub vault_id: String,
    pub mode: ProtectionMode,
    pub wrapped_key_b64: String,
    pub salt_b64: Option<String>,
    pub nonce_b64: Option<String>,
    pub kdf: Option<KdfParams>,
}

impl VaultBootstrap {
    pub fn load(path: &Path) -> CoreResult<Option<Self>> {
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read(path)
            .map_err(|e| CoreError::Storage(format!("Failed to read vault manifest: {e}")))?;
        let manifest: Self = serde_json::from_slice(&raw)
            .map_err(|_| CoreError::Storage("Vault manifest is corrupted.".into()))?;
        if manifest.format_version != BOOTSTRAP_FORMAT_VERSION {
            return Err(CoreError::Storage(
                "Unsupported vault manifest version.".into(),
            ));
        }
        Ok(Some(manifest))
    }

    pub fn save_atomic(&self, path: &Path) -> CoreResult<()> {
        let encoded = serde_json::to_vec_pretty(self)
            .map_err(|e| CoreError::Storage(format!("Failed to serialize vault manifest: {e}")))?;
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, &encoded)
            .map_err(|e| CoreError::Storage(format!("Failed to stage vault manifest: {e}")))?;
        fs::rename(&tmp_path, path)
            .map_err(|e| CoreError::Storage(format!("Failed to finalize vault manifest: {e}")))?;
        Ok(())
    }

    pub fn provision_os_protected(vault_id: String, keys: &VaultKeys) -> CoreResult<Self> {
        let wrapped =
            crate::storage::encryption::dpapi::protect_user_secret(keys.root_key_bytes())?;
        Ok(Self {
            format_version: BOOTSTRAP_FORMAT_VERSION,
            vault_id,
            mode: ProtectionMode::OsProtected,
            wrapped_key_b64: BASE64.encode(wrapped),
            salt_b64: None,
            nonce_b64: None,
            kdf: None,
        })
    }

    pub fn provision_passphrase(
        vault_id: String,
        keys: &VaultKeys,
        passphrase: &str,
        kdf: KdfParams,
    ) -> CoreResult<Self> {
        if passphrase.chars().count() < 8 {
            return Err(CoreError::InvalidInput(
                "Vault passphrase must be at least 8 characters.".into(),
            ));
        }
        let salt = random_bytes::<SALT_LEN>()?;
        let nonce = random_bytes::<NONCE_LEN>()?;
        let kek = derive_passphrase_kek(passphrase, &salt, &kdf)?;
        let aad = wrap_aad(&vault_id, &kdf);
        let wrapped = wrap_root_key(keys.root_key_bytes(), &kek, &nonce, &aad)?;
        Ok(Self {
            format_version: BOOTSTRAP_FORMAT_VERSION,
            vault_id,
            mode: ProtectionMode::Passphrase,
            wrapped_key_b64: BASE64.encode(wrapped),
            salt_b64: Some(BASE64.encode(salt)),
            nonce_b64: Some(BASE64.encode(nonce)),
            kdf: Some(kdf),
        })
    }

    pub fn unlock(&self, passphrase: Option<&str>) -> CoreResult<VaultKeys> {
        let wrapped = BASE64
            .decode(&self.wrapped_key_b64)
            .map_err(|_| CoreError::Storage("Invalid wrapped key encoding.".into()))?;

        match self.mode {
            ProtectionMode::OsProtected => {
                let raw = crate::storage::encryption::dpapi::unprotect_user_secret(&wrapped)?;
                if raw.len() != KEY_LEN {
                    return Err(CoreError::Storage("Unwrapped root key size invalid.".into()));
                }
                let mut root = [0u8; KEY_LEN];
                root.copy_from_slice(&raw);
                VaultKeys::from_root(root, &self.vault_id)
            }
            ProtectionMode::Passphrase => {
                let pw = passphrase.ok_or_else(|| {
                    CoreError::PermissionRequired("Passphrase is required to unlock vault.".into())
                })?;
                let kdf = self
                    .kdf
                    .as_ref()
                    .ok_or_else(|| CoreError::Storage("Missing KDF parameters.".into()))?;
                let salt_b64 = self
                    .salt_b64
                    .as_deref()
                    .ok_or_else(|| CoreError::Storage("Missing KDF salt.".into()))?;
                let nonce_b64 = self
                    .nonce_b64
                    .as_deref()
                    .ok_or_else(|| CoreError::Storage("Missing wrap nonce.".into()))?;
                let salt = BASE64
                    .decode(salt_b64)
                    .map_err(|_| CoreError::Storage("Invalid salt encoding.".into()))?;
                let nonce_vec = BASE64
                    .decode(nonce_b64)
                    .map_err(|_| CoreError::Storage("Invalid nonce encoding.".into()))?;
                if nonce_vec.len() != NONCE_LEN {
                    return Err(CoreError::Storage("Invalid wrap nonce length.".into()));
                }
                let mut nonce = [0u8; NONCE_LEN];
                nonce.copy_from_slice(&nonce_vec);

                let kek = derive_passphrase_kek(pw, &salt, kdf)?;
                let aad = wrap_aad(&self.vault_id, kdf);
                let root = unwrap_root_key(&wrapped, &kek, &nonce, &aad)?;
                VaultKeys::from_root(*root, &self.vault_id)
            }
        }
    }
}

fn wrap_aad(vault_id: &str, kdf: &KdfParams) -> Vec<u8> {
    format!(
        "clipvault-wrap-v1|{vault_id}|{}|{}|{}|{}",
        kdf.algorithm, kdf.m_cost_kib, kdf.t_cost, kdf.p_cost
    )
    .into_bytes()
}
