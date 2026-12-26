use windows::Win32::System::SystemInformation::{FIRMWARE_TABLE_PROVIDER, GetSystemFirmwareTable};
#[derive(Debug, Clone)]
pub struct SmbiosRecord {
    pub kind: u8,
    pub handle: u16,
    pub formatted: Vec<u8>,
    pub strings: Vec<String>,
}
#[derive(Debug, Clone)]
pub struct SmbiosTable {
    pub major: u8,
    pub minor: u8,
    pub revision: u8,
    pub records: Vec<SmbiosRecord>,
}
impl SmbiosRecord {
    pub fn string(&self, index: u8) -> Option<&str> {
        index
            .checked_sub(1)
            .and_then(|i| self.strings.get(i as usize))
            .map(String::as_str)
    }
}
impl SmbiosRecord {
    pub fn u8_at(&self, offset: usize) -> Option<u8> {
        self.formatted.get(offset).copied()
    }
    pub fn u16_at(&self, offset: usize) -> Option<u16> {
        Some(u16::from_le_bytes(
            self.formatted
                .get(offset..offset.checked_add(2)?)?
                .try_into()
                .ok()?,
        ))
    }
}
impl SmbiosRecord {
    pub fn u32_at(&self, offset: usize) -> Option<u32> {
        Some(u32::from_le_bytes(
            self.formatted
                .get(offset..offset.checked_add(4)?)?
                .try_into()
                .ok()?,
        ))
    }
    pub fn u64_at(&self, offset: usize) -> Option<u64> {
        Some(u64::from_le_bytes(
            self.formatted
                .get(offset..offset.checked_add(8)?)?
                .try_into()
                .ok()?,
        ))
    }
}
pub fn read_raw() -> Result<Vec<u8>, String> {
    let provider = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    let size = unsafe { GetSystemFirmwareTable(provider, 0, None) } as usize;
    if !(8..=16777216).contains(&size) {
        return Err(format!("Invalid SMBIOS size: {}", size));
    }
    let mut buffer = vec![0u8; size];
    let written = unsafe { GetSystemFirmwareTable(provider, 0, Some(&mut buffer)) } as usize;
    if written < 8 || written > buffer.len() {
        return Err(format!("SMBIOS read failed: {}", written));
    }
    buffer.truncate(written);
    Ok(buffer)
}
pub fn parse(raw: &[u8]) -> Result<SmbiosTable, String> {
    if raw.len() < 8 {
        return Err("Invalid SMBIOS header".into());
    }
    let length = u32::from_le_bytes(raw[4..8].try_into().map_err(|_| "Invalid length")?) as usize;
    if length > raw.len() - 8 {
        return Err("Truncated SMBIOS table".into());
    }
    let data = &raw[8..8 + length];
    let mut records = Vec::new();
    let mut pos = 0usize;
    let mut ended = false;
    while pos < data.len() {
        if data.len() - pos < 4 {
            return Err("Truncated SMBIOS record".into());
        }
        let kind = data[pos];
        let len = data[pos + 1] as usize;
        if len < 4 || len > data.len() - pos {
            return Err(format!("Invalid SMBIOS record length at {}", pos));
        }
        let handle = u16::from_le_bytes([data[pos + 2], data[pos + 3]]);
        let formatted = data[pos..pos + len].to_vec();
        let start = pos + len;

        let end = data[start..]
            .windows(2)
            .position(|w| w == [0, 0])
            .map(|i| start + i)
            .ok_or("Missing SMBIOS string terminator")?;
        let strings = if end == start {
            Vec::new()
        } else {
            data[start..end]
                .split(|b| *b == 0)
                .map(|s| String::from_utf8_lossy(s).trim().to_owned())
                .collect()
        };
        records.push(SmbiosRecord {
            kind,
            handle,
            formatted,
            strings,
        });
        pos = end + 2;
        if kind == 127 {
            ended = true;
            break;
        }
    }
    if !ended {
        return Err("Missing SMBIOS end-of-table record".into());
    }
    Ok(SmbiosTable {
        major: raw[1],
        minor: raw[2],
        revision: raw[3],
        records,
    })
}
pub fn detect() -> Result<SmbiosTable, String> {
    parse(&read_raw()?)
}
