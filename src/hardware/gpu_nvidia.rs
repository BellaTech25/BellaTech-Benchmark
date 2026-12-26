use libloading::os::windows::Library;
use serde::Serialize;
use std::ffi::c_char;
#[derive(Debug, Clone, Serialize)]
pub struct NvidiaDevice {
    pub architecture: Option<super::gpu_nvidia_arch::NvidiaArchitecture>,
    pub core_counts: Option<super::gpu_nvidia_arch::NvidiaCoreCounts>,
    pub ordinal: i32,
    pub name: String,
    pub compute_major: Option<u32>,
    pub compute_minor: Option<u32>,
    pub multiprocessors: Option<u32>,
    pub global_memory_bytes: Option<u64>,
    pub clock_khz: Option<u32>,
    pub memory_clock_khz: Option<u32>,
    pub memory_bus_bits: Option<u32>,
    pub l2_cache_bytes: Option<u32>,
    pub warp_size: Option<u32>,
    pub max_threads_per_sm: Option<u32>,
    pub luid_low: Option<u32>,
    pub luid_high: Option<i32>,
    pub node_mask: Option<u32>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NvidiaInventory {
    pub driver_api_version: Option<i32>,
    pub devices: Vec<NvidiaDevice>,
}
type CuInit = unsafe extern "system" fn(u32) -> i32;
type CuDriverGetVersion = unsafe extern "system" fn(*mut i32) -> i32;
type CuDeviceGetCount = unsafe extern "system" fn(*mut i32) -> i32;
type CuDeviceGet = unsafe extern "system" fn(*mut i32, i32) -> i32;
type CuDeviceGetName = unsafe extern "system" fn(*mut c_char, i32, i32) -> i32;
type CuDeviceGetAttribute = unsafe extern "system" fn(*mut i32, i32, i32) -> i32;
type CuDeviceTotalMem = unsafe extern "system" fn(*mut usize, i32) -> i32;
type CuDeviceGetLuid = unsafe extern "system" fn(*mut c_char, *mut u32, i32) -> i32;
const CUDA_SUCCESS: i32 = 0;
const ATTR_WARP_SIZE: i32 = 10;
const ATTR_CLOCK_RATE: i32 = 13;
const ATTR_MULTIPROCESSOR_COUNT: i32 = 16;
const ATTR_MEMORY_CLOCK_RATE: i32 = 36;
const ATTR_MEMORY_BUS_WIDTH: i32 = 37;
const ATTR_L2_CACHE_SIZE: i32 = 38;
const ATTR_MAX_THREADS_PER_SM: i32 = 39;
const ATTR_COMPUTE_MAJOR: i32 = 75;
const ATTR_COMPUTE_MINOR: i32 = 76;
fn load_cuda() -> Result<Library, String> {
    unsafe { Library::load_with_flags("nvcuda.dll", 0x00000800) }
        .map_err(|e| format!("CUDA driver unavailable: {e}"))
}
fn check_cuda(code: i32, operation: &str) -> Result<(), String> {
    if code == CUDA_SUCCESS {
        Ok(())
    } else {
        Err(format!("{operation} failed: CUDA error {code}"))
    }
}
fn attribute(query: CuDeviceGetAttribute, device: i32, id: i32) -> Option<u32> {
    let mut value = 0i32;
    let code = unsafe { query(&mut value, id, device) };
    if code == CUDA_SUCCESS {
        u32::try_from(value).ok()
    } else {
        None
    }
}
pub fn detect() -> Result<NvidiaInventory, String> {
    let library = load_cuda()?;

    let init = unsafe { library.get::<CuInit>(b"cuInit\0") }.map_err(|e| e.to_string())?;
    let count_fn = unsafe { library.get::<CuDeviceGetCount>(b"cuDeviceGetCount\0") }
        .map_err(|e| e.to_string())?;
    let get = unsafe { library.get::<CuDeviceGet>(b"cuDeviceGet\0") }.map_err(|e| e.to_string())?;
    let name_fn = unsafe { library.get::<CuDeviceGetName>(b"cuDeviceGetName\0") }
        .map_err(|e| e.to_string())?;
    let attr = unsafe { library.get::<CuDeviceGetAttribute>(b"cuDeviceGetAttribute\0") }
        .map_err(|e| e.to_string())?;
    let version_fn = unsafe { library.get::<CuDriverGetVersion>(b"cuDriverGetVersion\0") }.ok();
    let memory_fn = unsafe { library.get::<CuDeviceTotalMem>(b"cuDeviceTotalMem_v2\0") }.ok();
    let luid_fn = unsafe { library.get::<CuDeviceGetLuid>(b"cuDeviceGetLuid\0") }.ok();
    check_cuda(unsafe { init(0) }, "cuInit")?;
    let mut count = 0i32;
    check_cuda(unsafe { count_fn(&mut count) }, "cuDeviceGetCount")?;
    if !(0..=256).contains(&count) {
        return Err("Invalid CUDA device count".into());
    }
    let driver_api_version = version_fn.and_then(|f| {
        let mut v = 0i32;
        (unsafe { f(&mut v) } == CUDA_SUCCESS && v > 0).then_some(v)
    });
    let mut devices = Vec::new();
    for ordinal in 0..count {
        let mut device = 0i32;
        check_cuda(unsafe { get(&mut device, ordinal) }, "cuDeviceGet")?;
        let mut buffer = [0u8; 256];
        check_cuda(
            unsafe { name_fn(buffer.as_mut_ptr().cast(), 256, device) },
            "cuDeviceGetName",
        )?;
        let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
        let name = String::from_utf8_lossy(&buffer[..end]).into_owned();
        let global_memory_bytes = memory_fn.as_ref().and_then(|f| {
            let mut size = 0usize;
            (unsafe { f(&mut size, device) } == CUDA_SUCCESS).then_some(size as u64)
        });
        let identity = luid_fn.as_ref().and_then(|f| {
            let mut raw = [0u8; 8];
            let mut mask = 0u32;
            if unsafe { f(raw.as_mut_ptr().cast(), &mut mask, device) } != CUDA_SUCCESS {
                return None;
            }
            Some((
                u32::from_le_bytes(raw[..4].try_into().ok()?),
                i32::from_le_bytes(raw[4..].try_into().ok()?),
                mask,
            ))
        });
        let major = attribute(*attr, device, ATTR_COMPUTE_MAJOR);
        let minor = attribute(*attr, device, ATTR_COMPUTE_MINOR);
        let sm = attribute(*attr, device, ATTR_MULTIPROCESSOR_COUNT);
        let architecture = major
            .zip(minor)
            .and_then(|(a, b)| super::gpu_nvidia_arch::identify(a, b));
        let core_counts = major
            .zip(minor)
            .zip(sm)
            .map(|((a, b), c)| super::gpu_nvidia_arch::core_counts(&name, a, b, c));
        devices.push(NvidiaDevice {
            architecture,
            core_counts,
            ordinal,
            name,
            global_memory_bytes,
            compute_major: major,
            compute_minor: minor,
            multiprocessors: sm,
            clock_khz: attribute(*attr, device, ATTR_CLOCK_RATE),
            memory_clock_khz: attribute(*attr, device, ATTR_MEMORY_CLOCK_RATE),
            memory_bus_bits: attribute(*attr, device, ATTR_MEMORY_BUS_WIDTH),
            l2_cache_bytes: attribute(*attr, device, ATTR_L2_CACHE_SIZE),
            warp_size: attribute(*attr, device, ATTR_WARP_SIZE),
            max_threads_per_sm: attribute(*attr, device, ATTR_MAX_THREADS_PER_SM),
            luid_low: identity.map(|v| v.0),
            luid_high: identity.map(|v| v.1),
            node_mask: identity.map(|v| v.2),
        });
    }
    Ok(NvidiaInventory {
        driver_api_version,
        devices,
    })
}
pub fn match_luid(info: &NvidiaInventory, low: u32, high: i32) -> Option<NvidiaDevice> {
    let mut matches = info
        .devices
        .iter()
        .filter(|d| d.luid_low == Some(low) && d.luid_high == Some(high));
    let first = matches.next()?;
    if matches.next().is_some() {
        None
    } else {
        Some(first.clone())
    }
}
