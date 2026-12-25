use serde::Serialize;
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, RelationProcessorCore,
};
#[derive(Debug, Serialize)]
pub struct CoreInfo {
    pub physical_id: usize,
    pub efficiency_class: u8,
    pub logical_processors: Vec<u16>,
    pub processor_group: u16,
    pub smt: bool,
}
pub fn detect() -> Result<Vec<CoreInfo>, String> {
    unsafe {
        let mut len = 0u32;
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut len);
        if len == 0 {
            return Err("Unable to query CPU topology".into());
        }
        let mut buffer = vec![0u64; (len as usize).div_ceil(8)];
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            Some(buffer.as_mut_ptr().cast()),
            &mut len,
        )
        .map_err(|e| e.to_string())?;
        let mut offset = 0usize;
        let mut cores = Vec::new();
        while offset + 8 <= len as usize {
            let p = (buffer.as_ptr() as *const u8).add(offset);
            let size = std::ptr::read_unaligned(p.add(4).cast::<u32>()) as usize;
            if size < 48 || size > len as usize - offset {
                return Err("Invalid topology record".into());
            }
            let flags = *p.add(8);
            let efficiency_class = *p.add(9);
            let groups = std::ptr::read_unaligned(p.add(30).cast::<u16>()) as usize;
            if groups == 0 || 32 + groups * 16 > size {
                return Err("Invalid processor group data".into());
            }
            for g in 0..groups {
                let entry = p.add(32 + g * 16);
                let mask = std::ptr::read_unaligned(entry.cast::<u64>());
                let group = std::ptr::read_unaligned(entry.add(8).cast::<u16>());
                let logical_processors = (0u16..64)
                    .filter(|&bit| mask & (1u64 << bit) != 0)
                    .collect();
                cores.push(CoreInfo {
                    physical_id: cores.len(),
                    efficiency_class,
                    logical_processors,
                    processor_group: group,
                    smt: flags & 1 != 0,
                });
            }
            offset += size;
        }
        Ok(cores)
    }
}
