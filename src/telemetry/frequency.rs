use serde::Serialize;
use std::ffi::c_void;
#[repr(C)]
#[derive(Debug, Default, Clone, Serialize)]
pub struct ProcessorFrequency {
    pub number: u32,
    pub max_mhz: u32,
    pub current_mhz: u32,
    pub mhz_limit: u32,
    pub max_idle_state: u32,
    pub current_idle_state: u32,
}
#[link(name = "PowrProf")]
unsafe extern "system" {
    fn CallNtPowerInformation(
        level: i32,
        input: *mut c_void,
        input_len: u32,
        output: *mut c_void,
        output_len: u32,
    ) -> i32;
}
pub fn detect() -> Result<Vec<ProcessorFrequency>, String> {
    let count =
        unsafe { windows::Win32::System::Threading::GetActiveProcessorCount(0xFFFF) } as usize;
    if count == 0 {
        return Err("No active processors".into());
    }
    let mut data = vec![ProcessorFrequency::default(); count];
    let bytes = u32::try_from(count * std::mem::size_of::<ProcessorFrequency>())
        .map_err(|e| e.to_string())?;
    let status = unsafe {
        CallNtPowerInformation(11, std::ptr::null_mut(), 0, data.as_mut_ptr().cast(), bytes)
    };
    if status != 0 {
        return Err(format!("Power information error: 0x{:08X}", status as u32));
    }
    Ok(data)
}
