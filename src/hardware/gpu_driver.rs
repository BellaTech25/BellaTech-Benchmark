use serde::Serialize;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR};
#[derive(Debug, Clone, Serialize)]
pub struct GpuDriverInfo {
    pub name: Option<String>,
    pub manufacturer: Option<String>,
    pub provider: Option<String>,
    pub version: Option<String>,
    pub date_filetime: Option<u64>,
    pub date: Option<String>,
    pub hardware_ids: Vec<String>,
}
const DISPLAY_CLASS: GUID = GUID::from_u128(0x4d36e968_e325_11ce_bfc1_08002be10318);
struct DeviceSet(HDEVINFO);
impl Drop for DeviceSet {
    fn drop(&mut self) {
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}
fn property(
    set: HDEVINFO,
    device: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<(DEVPROPTYPE, Vec<u8>)> {
    let mut kind = DEVPROPTYPE::default();
    let mut size = 0u32;
    let _ =
        unsafe { SetupDiGetDevicePropertyW(set, device, key, &mut kind, None, Some(&mut size), 0) };
    if size == 0 || size > 1048576 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    unsafe {
        SetupDiGetDevicePropertyW(
            set,
            device,
            key,
            &mut kind,
            Some(&mut buffer),
            Some(&mut size),
            0,
        )
    }
    .ok()?;
    if size as usize > buffer.len() {
        return None;
    }
    buffer.truncate(size as usize);
    Some((kind, buffer))
}
fn utf16(data: &[u8]) -> Option<Vec<u16>> {
    if !data.len().is_multiple_of(2) {
        return None;
    }
    Some(
        data.as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect(),
    )
}
fn string_property(set: HDEVINFO, device: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<String> {
    let (kind, data) = property(set, device, key)?;
    if kind != DEVPROP_TYPE_STRING {
        return None;
    }
    let units = utf16(&data)?;
    let end = units.iter().position(|&v| v == 0)?;
    String::from_utf16(&units[..end])
        .ok()
        .filter(|s| !s.is_empty())
}
fn hardware_ids(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Vec<String> {
    let Some((kind, data)) = property(set, device, &DEVPKEY_Device_HardwareIds) else {
        return Vec::new();
    };
    if kind != DEVPROP_TYPE_STRING_LIST {
        return Vec::new();
    }
    let Some(units) = utf16(&data) else {
        return Vec::new();
    };
    if !units.ends_with(&[0, 0]) {
        return Vec::new();
    }
    units
        .split(|&v| v == 0)
        .take_while(|s| !s.is_empty())
        .filter_map(|s| String::from_utf16(s).ok())
        .collect()
}
fn date_property(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Option<u64> {
    let (kind, data) = property(set, device, &DEVPKEY_Device_DriverDate)?;
    if kind != DEVPROP_TYPE_FILETIME {
        return None;
    }
    Some(u64::from_le_bytes(data.try_into().ok()?))
}
pub fn detect() -> Result<Vec<GpuDriverInfo>, String> {
    let set = DeviceSet(
        unsafe { SetupDiGetClassDevsW(Some(&DISPLAY_CLASS), PCWSTR::null(), None, DIGCF_PRESENT) }
            .map_err(|e| e.to_string())?,
    );
    let mut drivers = Vec::new();
    for index in 0..1024u32 {
        let mut device = SP_DEVINFO_DATA {
            cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        if let Err(e) = unsafe { SetupDiEnumDeviceInfo(set.0, index, &mut device) } {
            if e.code().0 as u32 == 0x80070103 {
                return Ok(drivers);
            }
            return Err(e.to_string());
        }
        drivers.push(GpuDriverInfo {
            name: string_property(set.0, &device, &DEVPKEY_Device_FriendlyName)
                .or_else(|| string_property(set.0, &device, &DEVPKEY_Device_DeviceDesc)),
            manufacturer: string_property(set.0, &device, &DEVPKEY_Device_Manufacturer),
            provider: string_property(set.0, &device, &DEVPKEY_Device_DriverProvider),
            version: string_property(set.0, &device, &DEVPKEY_Device_DriverVersion),
            date_filetime: date_property(set.0, &device),
            date: date_property(set.0, &device).and_then(format_driver_date),
            hardware_ids: hardware_ids(set.0, &device),
        });
    }
    Err("Display device enumeration limit reached".into())
}
pub fn match_pci(
    drivers: &[GpuDriverInfo],
    vendor: u32,
    device: u32,
    subsystem: u32,
    revision: u32,
) -> Option<GpuDriverInfo> {
    let expected =
        format!("PCI\\VEN_{vendor:04X}&DEV_{device:04X}&SUBSYS_{subsystem:08X}&REV_{revision:02X}");
    let mut matches = drivers.iter().filter(|d| {
        d.hardware_ids
            .iter()
            .any(|id| id.eq_ignore_ascii_case(&expected))
    });
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(first.clone())
}
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::Time::FileTimeToSystemTime;
pub fn format_driver_date(value: u64) -> Option<String> {
    if value == 0 {
        return None;
    }
    let ft = FILETIME {
        dwLowDateTime: value as u32,
        dwHighDateTime: (value >> 32) as u32,
    };
    let mut st = SYSTEMTIME::default();
    unsafe { FileTimeToSystemTime(&ft, &mut st) }.ok()?;
    Some(format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_utf16() {
        assert_eq!(utf16(&[65, 0, 66, 0, 0, 0]), Some(vec![65, 66, 0]));
    }
    #[test]
    fn rejects_odd_utf16_buffer() {
        assert!(utf16(&[65, 0, 66]).is_none());
    }
    #[test]
    fn converts_filetime() {
        assert_eq!(
            format_driver_date(134261280000000000).as_deref(),
            Some("2026-06-17")
        );
    }
    #[test]
    fn rejects_empty_filetime() {
        assert!(format_driver_date(0).is_none());
    }
    fn sample_driver() -> GpuDriverInfo {
        GpuDriverInfo {
            name: Some("Test GPU".into()),
            manufacturer: None,
            provider: None,
            version: None,
            date_filetime: None,
            date: None,
            hardware_ids: vec![r"PCI\VEN_8086&DEV_A7A1&SUBSYS_8B78103C&REV_04".into()],
        }
    }
    #[test]
    fn matches_exact_pci() {
        assert!(match_pci(&[sample_driver()], 0x8086, 0xA7A1, 0x8B78103C, 4).is_some());
    }
    #[test]
    fn rejects_wrong_pci() {
        assert!(match_pci(&[sample_driver()], 0x10DE, 0xA7A1, 0x8B78103C, 4).is_none());
    }
    #[test]
    fn rejects_ambiguous_pci() {
        assert!(
            match_pci(
                &[sample_driver(), sample_driver()],
                0x8086,
                0xA7A1,
                0x8B78103C,
                4
            )
            .is_none()
        );
    }
}
