use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
struct TokenHandle(HANDLE);
impl Drop for TokenHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub fn is_elevated() -> Result<bool, String> {
    process_is_elevated(unsafe { GetCurrentProcess() })
}
pub(crate) fn process_is_elevated(process: HANDLE) -> Result<bool, String> {
    let mut raw = HANDLE::default();
    unsafe {
        OpenProcessToken(process, TOKEN_QUERY, &mut raw).map_err(|e| e.to_string())?;
    }
    let token = TokenHandle(raw);
    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned = 0u32;
    unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
        .map_err(|e| e.to_string())?;
    }
    if returned < std::mem::size_of::<TOKEN_ELEVATION>() as u32 {
        return Err("Incomplete elevation information".into());
    }
    Ok(elevation.TokenIsElevated != 0)
}
