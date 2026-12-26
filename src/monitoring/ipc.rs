use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::PSECURITY_DESCRIPTOR;
pub struct PipeHandle(HANDLE);
impl Drop for PipeHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_MESSAGE_SIZE: usize = 262144;
pub const CONNECTION_TIMEOUT_MS: u32 = 15000;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
pub fn generate_pipe_id() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.0 < 0 {
        return Err(format!("BCryptGenRandom failed: 0x{:08X}", status.0 as u32));
    }
    Ok(hex::encode(bytes))
}
pub fn generate_pipe_name() -> Result<String, String> {
    Ok(format!(
        r"\\.\pipe\BellaTech-Benchmark-{}",
        generate_pipe_id()?
    ))
}
pub struct SecurityDescriptor(PSECURITY_DESCRIPTOR);
impl Drop for SecurityDescriptor {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = LocalFree(Some(HLOCAL(self.0.0)));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_pipe_id() {
        let id = generate_pipe_id().unwrap();
        assert_eq!(id.len(), 64);
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
    }
    #[test]
    fn distinct_pipe_ids() {
        assert_ne!(generate_pipe_id().unwrap(), generate_pipe_id().unwrap());
    }
    #[test]
    fn local_pipe_name() {
        let name = generate_pipe_name().unwrap();
        assert!(name.starts_with(r"\\.\pipe\BellaTech-Benchmark-"));
        assert_eq!(name.len(), r"\\.\pipe\BellaTech-Benchmark-".len() + 64);
    }
}
use windows::Win32::Security::{
    Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW, SECURITY_ATTRIBUTES,
};
use windows::core::{Error, PCWSTR, w};
impl SecurityDescriptor {
    pub fn restricted() -> Result<Self, String> {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                w!("D:P(A;;GA;;;SY)(A;;GRGW;;;BA)(A;;GRGW;;;OW)"),
                1,
                &mut sd,
                None,
            )
        }
        .map_err(|e| e.to_string())?;
        Ok(Self(sd))
    }
}
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::Pipes::{
    CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
impl PipeHandle {
    pub fn create_server() -> Result<(Self, String), String> {
        let name = generate_pipe_name()?;
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let sd = SecurityDescriptor::restricted()?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0.0,
            bInheritHandle: false.into(),
        };
        let handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(wide.as_ptr()),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                65536,
                65536,
                CONNECTION_TIMEOUT_MS,
                Some(&attributes),
            )
        };
        if handle.is_invalid() {
            return Err(Error::from_thread().to_string());
        }
        Ok((Self(handle), name))
    }
}
#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn restricted_descriptor() {
        assert!(SecurityDescriptor::restricted().is_ok());
    }
    #[test]
    fn create_local_server() {
        assert!(PipeHandle::create_server().is_ok());
    }
}
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_MODE, OPEN_EXISTING, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::Pipes::{GetNamedPipeClientProcessId, GetNamedPipeServerProcessId};
pub fn valid_pipe_name(name: &str) -> bool {
    name.strip_prefix(r"\\.\pipe\BellaTech-Benchmark-")
        .is_some_and(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
}
impl PipeHandle {
    pub fn open_client(name: &str) -> Result<Self, String> {
        if !valid_pipe_name(name) {
            return Err("Invalid local pipe name".into());
        }
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                0x0012019B,
                FILE_SHARE_MODE(0),
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
        }
        .map_err(|e| e.to_string())?;
        Ok(Self(handle))
    }
}
impl PipeHandle {
    pub fn client_pid(&self) -> Result<u32, String> {
        let mut pid = 0u32;
        unsafe { GetNamedPipeClientProcessId(self.0, &mut pid) }.map_err(|e| e.to_string())?;
        if pid == 0 {
            return Err("Invalid client PID".into());
        }
        Ok(pid)
    }
}
impl PipeHandle {
    pub fn server_pid(&self) -> Result<u32, String> {
        let mut pid = 0u32;
        unsafe { GetNamedPipeServerProcessId(self.0, &mut pid) }.map_err(|e| e.to_string())?;
        if pid == 0 {
            return Err("Invalid server PID".into());
        }
        Ok(pid)
    }
}
#[cfg(test)]
mod validation_tests {
    use super::*;
    #[test]
    fn accepts_generated_name() {
        assert!(valid_pipe_name(&generate_pipe_name().unwrap()));
    }
    #[test]
    fn rejects_empty_name() {
        assert!(!valid_pipe_name(""));
    }
    #[test]
    fn rejects_remote_name() {
        assert!(!valid_pipe_name(r"\\remote\pipe\BellaTech-Benchmark-test"));
    }
    #[test]
    fn rejects_invalid_id() {
        assert!(!valid_pipe_name(&format!(
            r"\\.\pipe\BellaTech-Benchmark-{}",
            "z".repeat(64)
        )));
    }
}
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::ConnectNamedPipe;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connected,
    TimedOut,
    Cancelled,
    Failed(String),
}
struct EventHandle(HANDLE);
impl Drop for EventHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
impl EventHandle {
    fn new() -> Result<Self, String> {
        unsafe { CreateEventW(None, true, false, PCWSTR::null()) }
            .map(Self)
            .map_err(|e| e.to_string())
    }
}
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_PIPE_CONNECTED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
impl PipeHandle {
    pub fn connect(&mut self, timeout_ms: u32, cancelled: &AtomicBool) -> ConnectionStatus {
        if cancelled.load(Ordering::Acquire) {
            return ConnectionStatus::Cancelled;
        }
        let event = match EventHandle::new() {
            Ok(v) => v,
            Err(e) => return ConnectionStatus::Failed(e),
        };
        let mut operation = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        let started = unsafe { ConnectNamedPipe(self.0, Some(&mut operation)) };
        match started {
            Ok(()) => return ConnectionStatus::Connected,
            Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => {
                return ConnectionStatus::Connected;
            }
            Err(e) if e.code() == ERROR_IO_PENDING.to_hresult() => {}
            Err(e) => return ConnectionStatus::Failed(e.to_string()),
        }
        let start = Instant::now();
        let timeout = Duration::from_millis(timeout_ms as u64);
        let mut transferred = 0u32;
        let outcome = loop {
            if cancelled.load(Ordering::Acquire) {
                break ConnectionStatus::Cancelled;
            }
            let remaining = timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                break ConnectionStatus::TimedOut;
            }
            let wait =
                unsafe { WaitForSingleObject(event.0, remaining.as_millis().clamp(1, 50) as u32) };
            if wait == WAIT_OBJECT_0 {
                return match unsafe {
                    GetOverlappedResult(self.0, &operation, &mut transferred, true)
                } {
                    Ok(()) => ConnectionStatus::Connected,
                    Err(e) => ConnectionStatus::Failed(e.to_string()),
                };
            }
            if wait != WAIT_TIMEOUT {
                break ConnectionStatus::Failed(Error::from_thread().to_string());
            }
        };
        unsafe {
            let _ = CancelIoEx(self.0, Some(&operation));
            let _ = GetOverlappedResult(self.0, &operation, &mut transferred, true);
        }
        outcome
    }
}
#[cfg(test)]
mod connection_tests {
    use super::*;
    #[test]
    fn connection_timeout() {
        let (mut server, _) = PipeHandle::create_server().unwrap();
        assert_eq!(
            server.connect(100, &AtomicBool::new(false)),
            ConnectionStatus::TimedOut
        );
    }
    #[test]
    fn connection_cancelled() {
        let (mut server, _) = PipeHandle::create_server().unwrap();
        assert_eq!(
            server.connect(1000, &AtomicBool::new(true)),
            ConnectionStatus::Cancelled
        );
    }
    #[test]
    fn local_connection() {
        let (mut server, name) = PipeHandle::create_server().unwrap();
        let client = PipeHandle::open_client(&name).unwrap();
        assert_eq!(
            server.connect(1000, &AtomicBool::new(false)),
            ConnectionStatus::Connected
        );
        assert_eq!(server.client_pid().unwrap(), std::process::id());
        assert_eq!(client.server_pid().unwrap(), std::process::id());
    }
    #[test]
    fn pending_cancellation() {
        let (mut server, _) = PipeHandle::create_server().unwrap();
        let cancel = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(100));
                cancel.store(true, Ordering::Release);
            });
            assert_eq!(server.connect(5000, &cancel), ConnectionStatus::Cancelled);
        });
    }
}
