use serde::Serialize;
use windows::Win32::System::SystemInformation::{
    CACHE_RELATIONSHIP, GetLogicalProcessorInformationEx, RelationCache,
    SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
#[derive(Debug, Clone, Serialize)]
pub struct CacheInstance {
    pub level: u8,
    pub cache_type: String,
    pub size_bytes: u32,
    pub line_size: u16,
    pub associativity: u8,
    pub logical_processors: Vec<(u16, u16)>,
}
pub fn detect() -> Result<Vec<CacheInstance>, String> {
    let mut len = 0u32;
    unsafe {
        let _ = GetLogicalProcessorInformationEx(RelationCache, None, &mut len);
    }
    if len == 0 || len > 16 * 1024 * 1024 {
        return Err("Invalid cache information size".into());
    }
    let mut buffer = vec![0u64; (len as usize).div_ceil(8)];
    unsafe {
        GetLogicalProcessorInformationEx(RelationCache, Some(buffer.as_mut_ptr().cast()), &mut len)
            .map_err(|e| e.to_string())?;
    }
    if len as usize > buffer.len() * 8 {
        return Err("Invalid cache buffer length".into());
    }
    let data = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), len as usize) };
    parse(data)
}
fn parse(data: &[u8]) -> Result<Vec<CacheInstance>, String> {
    let mut offset = 0usize;
    let mut caches = Vec::new();
    let base = std::mem::offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous);
    let masks = std::mem::offset_of!(CACHE_RELATIONSHIP, Anonymous);
    while offset < data.len() {
        let remaining = &data[offset..];
        if remaining.len() < 8 {
            return Err("Incomplete cache header".into());
        }
        let size = u32::from_le_bytes(remaining[4..8].try_into().unwrap()) as usize;
        if size < base + masks + 16 || size > remaining.len() {
            return Err("Invalid cache record size".into());
        }
        let record = &remaining[..size];
        let relation = i32::from_le_bytes(record[..4].try_into().unwrap());
        if relation != RelationCache.0 {
            return Err("Unexpected cache relationship".into());
        }
        let c = &record[base..];
        let groups = u16::from_le_bytes(c[30..32].try_into().unwrap()) as usize;
        let groups = groups.max(1);
        if masks + groups * 16 > c.len() {
            return Err("Invalid cache group masks".into());
        }
        let mut logical_processors = Vec::new();
        for i in 0..groups {
            let start = masks + i * 16;
            let mask = u64::from_le_bytes(c[start..start + 8].try_into().unwrap());
            let group = u16::from_le_bytes(c[start + 8..start + 10].try_into().unwrap());
            for bit in 0u16..64 {
                if mask & (1u64 << bit) != 0 {
                    logical_processors.push((group, bit));
                }
            }
        }
        let kind = u32::from_le_bytes(c[8..12].try_into().unwrap());
        caches.push(CacheInstance {
            level: c[0],
            cache_type: match kind {
                0 => "Unified",
                1 => "Instruction",
                2 => "Data",
                3 => "Trace",
                _ => "Unknown",
            }
            .into(),
            size_bytes: u32::from_le_bytes(c[4..8].try_into().unwrap()),
            line_size: u16::from_le_bytes(c[2..4].try_into().unwrap()),
            associativity: c[1],
            logical_processors,
        });
        offset += size;
    }
    Ok(caches)
}
#[derive(Debug, Clone, Serialize)]
pub struct CacheSummary {
    pub level: u8,
    pub cache_type: String,
    pub instances: usize,
    pub total_bytes: u64,
}
pub fn summarize(caches: &[CacheInstance]) -> Vec<CacheSummary> {
    let mut groups = std::collections::BTreeMap::<(u8, String), (usize, u64)>::new();
    for cache in caches {
        let entry = groups
            .entry((cache.level, cache.cache_type.clone()))
            .or_default();
        entry.0 += 1;
        entry.1 += u64::from(cache.size_bytes);
    }
    groups
        .into_iter()
        .map(
            |((level, cache_type), (instances, total_bytes))| CacheSummary {
                level,
                cache_type,
                instances,
                total_bytes,
            },
        )
        .collect()
}
