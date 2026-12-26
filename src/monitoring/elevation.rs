use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevationResult {
    Launched,
    VerifiedElevated,
    AlreadyElevated,
    Cancelled,
    Failed(i32),
    Unconfirmed,
}
struct ProcessHandle(HANDLE);
impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
fn classify_error(code: i32) -> ElevationResult {
    if code as u32 == 0x800704C7 {
        ElevationResult::Cancelled
    } else {
        ElevationResult::Failed(code)
    }
}
pub fn request_elevation() -> Result<ElevationResult, String> {
    if super::privileges::is_elevated()? {
        return Ok(ElevationResult::AlreadyElevated);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path: Vec<u16> = exe
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(path.as_ptr()),
        lpParameters: w!("--advanced-monitoring"),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    if let Err(error) = unsafe { ShellExecuteExW(&mut info) } {
        return Ok(classify_error(error.code().0));
    }
    if info.hProcess.is_invalid() {
        return Ok(ElevationResult::Unconfirmed);
    }
    let _process = ProcessHandle(info.hProcess);
    match super::privileges::process_is_elevated(info.hProcess) {
        Ok(true) => Ok(ElevationResult::VerifiedElevated),
        _ => Ok(ElevationResult::Unconfirmed),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled() {
        assert_eq!(
            classify_error(0x800704C7u32 as i32),
            ElevationResult::Cancelled
        );
    }
    #[test]
    fn access_denied() {
        let code = 0x80070005u32 as i32;
        assert_eq!(classify_error(code), ElevationResult::Failed(code));
    }
    #[test]
    fn file_not_found() {
        let code = 0x80070002u32 as i32;
        assert_eq!(classify_error(code), ElevationResult::Failed(code));
    }
}
