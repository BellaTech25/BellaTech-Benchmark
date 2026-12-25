use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;
struct NativeBlob(CRYPT_INTEGER_BLOB);
impl Drop for NativeBlob {
    fn drop(&mut self) {
        if !self.0.pbData.is_null() {
            unsafe {
                for i in 0..self.0.cbData as usize {
                    std::ptr::write_volatile(self.0.pbData.add(i), 0);
                }
                let _ = LocalFree(Some(HLOCAL(self.0.pbData.cast())));
            }
        }
    }
}
pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    transform(data, true)
}
pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    transform(data, false)
}
fn transform(data: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    if data.is_empty() || data.len() > 65536 {
        return Err("Invalid DPAPI input size".into());
    }
    let mut input = data.to_vec();
    let blob = CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_mut_ptr(),
    };
    let mut output = NativeBlob(CRYPT_INTEGER_BLOB::default());
    let result = unsafe {
        if encrypt {
            CryptProtectData(
                &blob,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output.0,
            )
        } else {
            CryptUnprotectData(
                &blob,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output.0,
            )
        }
    };
    for b in &mut input {
        unsafe {
            std::ptr::write_volatile(b, 0);
        }
    }
    result.map_err(|e| e.to_string())?;
    if output.0.pbData.is_null() || output.0.cbData == 0 || output.0.cbData > 131072 {
        return Err("Invalid DPAPI output".into());
    }
    Ok(unsafe { std::slice::from_raw_parts(output.0.pbData, output.0.cbData as usize) }.to_vec())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpapi_roundtrip() {
        let plain = b"BellaTech DPAPI Test";
        let encrypted = protect(plain).unwrap();
        assert_ne!(encrypted.as_slice(), plain);
        assert_eq!(unprotect(&encrypted).unwrap().as_slice(), plain);
    }
    #[test]
    fn dpapi_rejects_invalid_data() {
        assert!(unprotect(b"invalid ciphertext").is_err());
        assert!(protect(b"").is_err());
    }
}
