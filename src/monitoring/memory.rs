use serde::Serialize;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
#[derive(Debug, Clone, Serialize)]
pub struct MemorySample {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f64,
    pub commit_limit_bytes: u64,
    pub commit_available_bytes: u64,
}
pub fn sample() -> Result<MemorySample, String> {
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut m) }.map_err(|e| e.to_string())?;
    if m.ullTotalPhys == 0 || m.ullAvailPhys > m.ullTotalPhys {
        return Err("Invalid physical memory counters".into());
    }
    let used = m.ullTotalPhys - m.ullAvailPhys;
    Ok(MemorySample {
        total_bytes: m.ullTotalPhys,
        available_bytes: m.ullAvailPhys,
        used_bytes: used,
        usage_percent: used as f64 / m.ullTotalPhys as f64 * 100.0,
        commit_limit_bytes: m.ullTotalPageFile,
        commit_available_bytes: m.ullAvailPageFile,
    })
}
