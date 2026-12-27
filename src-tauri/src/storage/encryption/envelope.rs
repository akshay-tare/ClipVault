//! Authenticated binary envelope format (`CVE1`) for encrypted vault objects.
//!
//! Each immutable blob (e.g., an encrypted clipboard image) is stored as:
//! `b"CVE1" (4 bytes) || nonce (12 bytes) || AES-256-GCM ciphertext + tag (16+ bytes)`.
//! Every object uses a fresh HKDF-derived key and fresh random 96-bit nonce,
//! with AAD binding version, vault ID, object ID, and purpose to prevent
//! swapping or replay across records.

use crate::core::error::{CoreError, CoreResult};
use crate::storage::encryption::keys::{random_bytes, VaultKeys, NONCE_LEN};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};

/// 4-byte magic prefix identifying ClipVault Envelope format version 1.
const ENVELOPE_MAGIC: &[u8; 4] = b"CVE1"; // ClipVault Envelope v1
/// Total byte length of the unencrypted envelope header (`magic + nonce`).
const HEADER_LEN: usize = 4 + NONCE_LEN;

/// Constructs domain-separated Associated Authenticated Data (AAD) for an object.
///
/// Binding `vault_id`, `object_id`, and `purpose` ensures ciphertext copied from
/// another object or vault fails GCM authentication on decrypt.
fn build_aad(vault_id: &str, object_id: &str, purpose: &str) -> Vec<u8> {
    format!("v1|{vault_id}|{object_id}|{purpose}").into_bytes()
}

/// Encrypts an immutable object using a fresh HKDF-derived key, fresh 96-bit nonce,
/// and authenticated AAD binding version, vault ID, object ID, and purpose.
///
/// Returns the serialized `CVE1` envelope ready to write to disk.
///
/// # Errors
/// Returns [`CoreError::Storage`] if key derivation, nonce generation, or
/// AES-256-GCM encryption fails.
pub fn encrypt_object(
    keys: &VaultKeys,
    vault_id: &str,
    object_id: &str,
    purpose: &str,
    plaintext: &[u8],
) -> CoreResult<Vec<u8>> {
    let obj_key = keys.derive_object_instance_key(vault_id, object_id)?;
    let nonce_bytes = random_bytes::<NONCE_LEN>()?;
    let aad = build_aad(vault_id, object_id, purpose);

    let cipher = Aes256Gcm::new_from_slice(obj_key.as_slice())
        .map_err(|_| CoreError::Storage("Failed to initialize object cipher.".into()))?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| CoreError::Storage("Failed to encrypt object.".into()))?;

    // Layout: [4-byte magic "CVE1"][12-byte nonce][ciphertext + 16-byte GCM tag].
    let mut out = Vec::with_capacity(HEADER_LEN + ciphertext.len());
    out.extend_from_slice(ENVELOPE_MAGIC);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Authenticates and decrypts an object envelope created by [`encrypt_object`].
///
/// # Errors
/// Returns [`CoreError::Storage`] if the envelope is shorter than the header plus
/// the 16-byte GCM authentication tag, has an unrecognized magic header, or if
/// key derivation / cipher initialization fails. Returns
/// [`CoreError::PermissionRequired`] if GCM authentication fails (wrong key,
/// tampered bytes, or mismatched AAD).
pub fn decrypt_object(
    keys: &VaultKeys,
    vault_id: &str,
    object_id: &str,
    purpose: &str,
    envelope: &[u8],
) -> CoreResult<Vec<u8>> {
    // Must hold at least the header plus the 16-byte AES-GCM authentication tag.
    if envelope.len() < HEADER_LEN + 16 {
        return Err(CoreError::Storage("Encrypted envelope is truncated.".into()));
    }
    if &envelope[..4] != ENVELOPE_MAGIC {
        return Err(CoreError::Storage("Unsupported envelope header.".into()));
    }
    let nonce_bytes = &envelope[4..HEADER_LEN];
    let ciphertext = &envelope[HEADER_LEN..];
    let aad = build_aad(vault_id, object_id, purpose);

    let obj_key = keys.derive_object_instance_key(vault_id, object_id)?;
    let cipher = Aes256Gcm::new_from_slice(obj_key.as_slice())
        .map_err(|_| CoreError::Storage("Failed to initialize object cipher.".into()))?;
    cipher
        .decrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: ciphertext,
                aad: &aad,
            },
        )
        .map_err(|_| CoreError::PermissionRequired("Encrypted object failed authentication.".into()))
}
