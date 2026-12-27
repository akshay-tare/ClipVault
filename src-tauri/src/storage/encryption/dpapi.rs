//! Platform-scoped OS secret protection for ClipVault's vault root key.
//!
//! On Windows, uses user-scoped DPAPI (`CryptProtectData` / `CryptUnprotectData`)
//! without UI prompts so only the same OS user account can decrypt the key.
//! Non-Windows platforms currently return [`CoreError::Unsupported`], directing
//! callers to passphrase mode.

use crate::core::error::{CoreError, CoreResult};
use zeroize::Zeroizing;

/// Protects `plaintext` with user-scoped Windows DPAPI.
///
/// Uses `CRYPTPROTECT_UI_FORBIDDEN` and never sets `CRYPTPROTECT_LOCAL_MACHINE`,
/// ensuring the protected blob is bound to the current Windows user profile and
/// never triggers unexpected OS dialogs.
///
/// # Errors
/// Returns [`CoreError::PermissionRequired`] if `CryptProtectData` fails or
/// returns a null buffer.
#[cfg(target_os = "windows")]
pub fn protect_user_secret(plaintext: &[u8]) -> CoreResult<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: plaintext.len() as u32,
        pbData: plaintext.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    // Null-terminated UTF-16 description stored inside the DPAPI blob metadata.
    let desc: Vec<u16> = "ClipVault Vault Key\0".encode_utf16().collect();

    // User-scoped DPAPI (never CRYPTPROTECT_LOCAL_MACHINE)
    let ok = unsafe {
        CryptProtectData(
            &input,
            desc.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 || output.pbData.is_null() {
        return Err(CoreError::PermissionRequired(
            "Windows DPAPI failed to protect vault key.".into(),
        ));
    }
    // Copy into a Rust-owned Vec before freeing Windows' heap allocation via LocalFree.
    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(output.pbData as _);
    }
    Ok(bytes)
}

/// Unprotects a Windows DPAPI blob created by [`protect_user_secret`].
///
/// Returns the decrypted secret inside [`Zeroizing`] so it is wiped from memory
/// when dropped.
///
/// # Errors
/// Returns [`CoreError::PermissionRequired`] if `CryptUnprotectData` fails or
/// returns a null buffer (for example, when run under a different user account).
#[cfg(target_os = "windows")]
pub fn unprotect_user_secret(ciphertext: &[u8]) -> CoreResult<Zeroizing<Vec<u8>>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: ciphertext.len() as u32,
        pbData: ciphertext.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 || output.pbData.is_null() {
        return Err(CoreError::PermissionRequired(
            "Windows DPAPI failed to unlock vault key.".into(),
        ));
    }
    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(output.pbData as _);
    }
    // Wrap plaintext secret in Zeroizing so drop scrubs the heap allocation.
    Ok(Zeroizing::new(bytes))
}

/// Fallback stub on non-Windows platforms where OS keychain integration is not yet implemented.
///
/// # Errors
/// Always returns [`CoreError::Unsupported`].
#[cfg(not(target_os = "windows"))]
pub fn protect_user_secret(_plaintext: &[u8]) -> CoreResult<Vec<u8>> {
    Err(CoreError::Unsupported(
        "OS keychain provider is not yet implemented on this platform. Use passphrase mode."
            .into(),
    ))
}

/// Fallback stub on non-Windows platforms where OS keychain integration is not yet implemented.
///
/// # Errors
/// Always returns [`CoreError::Unsupported`].
#[cfg(not(target_os = "windows"))]
pub fn unprotect_user_secret(_ciphertext: &[u8]) -> CoreResult<Zeroizing<Vec<u8>>> {
    Err(CoreError::Unsupported(
        "OS keychain provider is not yet implemented on this platform. Use passphrase mode."
            .into(),
    ))
}
