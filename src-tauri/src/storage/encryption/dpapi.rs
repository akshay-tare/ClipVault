use crate::core::error::{CoreError, CoreResult};
use zeroize::Zeroizing;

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
    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(output.pbData as _);
    }
    Ok(bytes)
}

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
    Ok(Zeroizing::new(bytes))
}

#[cfg(not(target_os = "windows"))]
pub fn protect_user_secret(_plaintext: &[u8]) -> CoreResult<Vec<u8>> {
    Err(CoreError::Unsupported(
        "OS keychain provider is not yet implemented on this platform. Use passphrase mode."
            .into(),
    ))
}

#[cfg(not(target_os = "windows"))]
pub fn unprotect_user_secret(_ciphertext: &[u8]) -> CoreResult<Zeroizing<Vec<u8>>> {
    Err(CoreError::Unsupported(
        "OS keychain provider is not yet implemented on this platform. Use passphrase mode."
            .into(),
    ))
}
