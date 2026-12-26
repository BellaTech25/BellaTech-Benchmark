use super::smbios::{self, SmbiosRecord, SmbiosTable};
use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct MemoryDevice {
    pub handle: u16,
    pub array_handle: Option<u16>,
    pub installed: Option<bool>,
    pub capacity_bytes: Option<u64>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
    pub locator: Option<String>,
    pub bank: Option<String>,
    pub memory_type: Option<u8>,
    pub form_factor: Option<u8>,
    pub speed_mts: Option<u32>,
    pub configured_speed_mts: Option<u32>,
    pub data_width: Option<u16>,
    pub total_width: Option<u16>,
    pub voltage_mv: Option<u16>,
    pub ranks: Option<u8>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MemoryArray {
    pub handle: u16,
    pub maximum_capacity_bytes: Option<u64>,
    pub slots: Option<u16>,
    pub usage: Option<u8>,
    pub error_correction: Option<u8>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MemoryInfo {
    pub arrays: Vec<MemoryArray>,
    pub devices: Vec<MemoryDevice>,
}
fn capacity(r: &SmbiosRecord) -> Option<u64> {
    let size = r.u16_at(0x0C)?;
    match size {
        0 => Some(0),
        0xFFFF => None,
        0x7FFF => r
            .u32_at(0x1C)
            .map(|v| u64::from(v & 0x7FFFFFFF) * 1048576)
            .filter(|v| *v > 0),
        v if v & 0x8000 != 0 => Some(u64::from(v & 0x7FFF) * 1024),
        v => Some(u64::from(v) * 1048576),
    }
}
fn maximum_capacity(r: &SmbiosRecord) -> Option<u64> {
    match r.u32_at(0x07)? {
        0 => None,
        0x80000000 => r.u64_at(0x0F).filter(|v| *v > 0),
        v => Some(u64::from(v) * 1024),
    }
}
fn text(r: &SmbiosRecord, offset: usize) -> Option<String> {
    r.u8_at(offset)
        .and_then(|i| r.string(i))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
fn speed(r: &SmbiosRecord, offset: usize, extended: usize) -> Option<u32> {
    match r.u16_at(offset)? {
        0 => None,
        0xFFFF => r.u32_at(extended).filter(|v| *v > 0),
        v => Some(u32::from(v)),
    }
}
fn width(r: &SmbiosRecord, offset: usize) -> Option<u16> {
    r.u16_at(offset).filter(|v| *v != 0 && *v != 0xFFFF)
}
fn decode_device(r: &SmbiosRecord) -> MemoryDevice {
    let capacity_bytes = capacity(r);
    MemoryDevice {
        handle: r.handle,
        array_handle: r.u16_at(0x04),
        installed: capacity_bytes.map(|v| v > 0),
        capacity_bytes,
        manufacturer: text(r, 0x17),
        part_number: text(r, 0x1A),
        locator: text(r, 0x10),
        bank: text(r, 0x11),
        memory_type: r.u8_at(0x12),
        form_factor: r.u8_at(0x0E),
        speed_mts: speed(r, 0x15, 0x54),
        configured_speed_mts: speed(r, 0x20, 0x58),
        data_width: width(r, 0x0A),
        total_width: width(r, 0x08),
        voltage_mv: r.u16_at(0x26).filter(|v| *v > 0),
        ranks: r.u8_at(0x1B).map(|v| v & 0x0F).filter(|v| *v > 0),
    }
}
fn decode_array(r: &SmbiosRecord) -> MemoryArray {
    MemoryArray {
        handle: r.handle,
        maximum_capacity_bytes: maximum_capacity(r),
        slots: r.u16_at(0x0D),
        usage: r.u8_at(0x05),
        error_correction: r.u8_at(0x06),
    }
}
pub fn from_table(table: &SmbiosTable) -> MemoryInfo {
    MemoryInfo {
        arrays: table
            .records
            .iter()
            .filter(|r| r.kind == 16)
            .map(decode_array)
            .collect(),
        devices: table
            .records
            .iter()
            .filter(|r| r.kind == 17)
            .map(decode_device)
            .collect(),
    }
}
pub fn detect() -> Result<MemoryInfo, String> {
    Ok(from_table(&smbios::detect()?))
}
pub fn memory_type_name(value: Option<u8>) -> &'static str {
    match value {
        Some(18) => "DDR",
        Some(19) => "DDR2",
        Some(24) => "DDR3",
        Some(26) => "DDR4",
        Some(27) => "LPDDR",
        Some(28) => "LPDDR2",
        Some(29) => "LPDDR3",
        Some(30) => "LPDDR4",
        Some(34) => "DDR5",
        Some(35) => "LPDDR5",
        _ => "Unknown",
    }
}
pub fn form_factor_name(value: Option<u8>) -> &'static str {
    match value {
        Some(5) => "Chip",
        Some(8) => "Proprietary Card",
        Some(9) => "DIMM",
        Some(11) => "Row of chips",
        Some(12) => "RIMM",
        Some(13) => "SO-DIMM",
        Some(15) => "FB-DIMM",
        Some(16) => "Die",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record() -> SmbiosRecord {
        SmbiosRecord {
            kind: 17,
            handle: 1,
            formatted: vec![0; 100],
            strings: Vec::new(),
        }
    }
    #[test]
    fn empty_slot() {
        assert_eq!(capacity(&record()), Some(0));
    }
    #[test]
    fn unknown_capacity() {
        let mut r = record();
        r.formatted[12..14].copy_from_slice(&0xFFFFu16.to_le_bytes());
        assert_eq!(capacity(&r), None);
    }
    #[test]
    fn standard_capacity() {
        let mut r = record();
        r.formatted[12..14].copy_from_slice(&16384u16.to_le_bytes());
        assert_eq!(capacity(&r), Some(16u64 * 1073741824));
    }
    #[test]
    fn extended_capacity() {
        let mut r = record();
        r.formatted[12..14].copy_from_slice(&0x7FFFu16.to_le_bytes());
        r.formatted[28..32].copy_from_slice(&65536u32.to_le_bytes());
        assert_eq!(capacity(&r), Some(64u64 * 1073741824));
    }
    #[test]
    fn memory_names() {
        assert_eq!(memory_type_name(Some(26)), "DDR4");
        assert_eq!(memory_type_name(Some(34)), "DDR5");
        assert_eq!(form_factor_name(Some(13)), "SO-DIMM");
        assert_eq!(memory_type_name(None), "Unknown");
    }
}
