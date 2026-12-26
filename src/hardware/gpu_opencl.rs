use opencl3::{
    device::{CL_DEVICE_TYPE_ALL, Device},
    platform::get_platforms,
};
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenClPlatform {
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub profile: String,
    pub extensions: Vec<String>,
    pub devices: Vec<OpenClDevice>,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenClDevice {
    pub amd_attributes: Option<super::gpu_amd::AmdGpuAttributes>,
    pub identity: Option<OpenClIdentity>,
    pub memory: OpenClMemory,
    pub floating_point: OpenClFloatingPoint,
    pub intel_topology: Option<IntelGpuTopology>,
    pub name: String,
    pub vendor: String,
    pub vendor_id: Option<u32>,
    pub version: String,
    pub driver_version: String,
    pub opencl_c_version: Option<String>,
    pub device_type_raw: Option<u64>,
    pub compute_units: Option<u32>,
    pub max_clock_mhz: Option<u32>,
    pub global_memory_bytes: Option<u64>,
    pub local_memory_bytes: Option<u64>,
    pub max_work_group_size: Option<usize>,
    pub extensions: Vec<String>,
}
fn decode_device(d: &Device) -> OpenClDevice {
    OpenClDevice {
        identity: decode_identity(d),
        memory: decode_memory(d),
        floating_point: decode_floating(d),
        intel_topology: decode_intel(d),
        amd_attributes: super::gpu_amd::detect(d),
        name: d.name().unwrap_or_default(),
        vendor: d.vendor().unwrap_or_default(),
        vendor_id: d.vendor_id().ok(),
        version: d.version().unwrap_or_default(),
        driver_version: d.driver_version().unwrap_or_default(),
        opencl_c_version: d.opencl_c_version().ok(),
        device_type_raw: d.dev_type().ok(),
        compute_units: d.max_compute_units().ok(),
        max_clock_mhz: d.max_clock_frequency().ok(),
        global_memory_bytes: d.global_mem_size().ok(),
        local_memory_bytes: d.local_mem_size().ok(),
        max_work_group_size: d.max_work_group_size().ok(),
        extensions: d
            .extensions()
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
    }
}
pub fn detect() -> Result<Vec<OpenClPlatform>, String> {
    let platforms = get_platforms().map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for p in platforms {
        let ids = match p.get_devices(CL_DEVICE_TYPE_ALL) {
            Ok(ids) => ids,
            Err(e) if e.0 == -1 => Vec::new(),
            Err(e) => return Err(e.to_string()),
        };
        let devices = ids
            .into_iter()
            .map(|id| decode_device(&Device::new(id)))
            .collect();
        result.push(OpenClPlatform {
            name: p.name().unwrap_or_default(),
            vendor: p.vendor().unwrap_or_default(),
            version: p.version().unwrap_or_default(),
            profile: p.profile().unwrap_or_default(),
            extensions: p
                .extensions()
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            devices,
        });
    }
    Ok(result)
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenClMemory {
    pub address_bits: Option<u32>,
    pub max_allocation_bytes: Option<u64>,
    pub cache_type: Option<u32>,
    pub cache_line_bytes: Option<u32>,
    pub cache_bytes: Option<u64>,
    pub unified_memory: Option<bool>,
    pub svm_flags: Option<u64>,
}
fn decode_memory(d: &Device) -> OpenClMemory {
    OpenClMemory {
        address_bits: d.address_bits().ok(),
        max_allocation_bytes: d.max_mem_alloc_size().ok(),
        cache_type: d.global_mem_cache_type().ok(),
        cache_line_bytes: d.global_mem_cacheline_size().ok(),
        cache_bytes: d.global_mem_cache_size().ok(),
        unified_memory: d.host_unified_memory().ok(),
        svm_flags: d.svm_capabilities().ok(),
    }
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenClFloatingPoint {
    pub fp16_flags: Option<u64>,
    pub fp32_flags: Option<u64>,
    pub fp64_flags: Option<u64>,
    pub native_fp16_width: Option<u32>,
    pub native_fp32_width: Option<u32>,
    pub native_fp64_width: Option<u32>,
}
fn decode_floating(d: &Device) -> OpenClFloatingPoint {
    OpenClFloatingPoint {
        fp16_flags: d.half_fp_config().ok(),
        fp32_flags: d.single_fp_config().ok(),
        fp64_flags: d.double_fp_config().ok(),
        native_fp16_width: d.native_vector_width_half().ok(),
        native_fp32_width: d.native_vector_width_float().ok(),
        native_fp64_width: d.native_vector_width_double().ok(),
    }
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct IntelGpuTopology {
    pub slices: Option<u32>,
    pub subslices_per_slice: Option<u32>,
    pub eus_per_subslice: Option<u32>,
    pub threads_per_eu: Option<u32>,
}
fn decode_intel(d: &Device) -> Option<IntelGpuTopology> {
    if d.vendor_id().ok() != Some(0x8086) {
        return None;
    }
    let ext = d.extensions().ok()?;
    if !ext
        .split_whitespace()
        .any(|e| e == "cl_intel_device_attribute_query")
    {
        return None;
    }
    Some(IntelGpuTopology {
        slices: d.device_num_slices_intel().ok(),
        subslices_per_slice: d.device_num_sub_slices_per_slice_intel().ok(),
        eus_per_subslice: d.device_num_eus_per_sub_slice_intel().ok(),
        threads_per_eu: d.device_num_threads_per_eu_intel().ok(),
    })
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenClIdentity {
    pub device_uuid: Option<String>,
    pub driver_uuid: Option<String>,
    pub luid_low: Option<u32>,
    pub luid_high: Option<i32>,
    pub node_mask: Option<u32>,
}
fn decode_identity(d: &Device) -> Option<OpenClIdentity> {
    let ext = d.extensions().ok()?;
    if !ext.split_whitespace().any(|e| e == "cl_khr_device_uuid") {
        return None;
    }
    let valid = d.luid_valid_khr().unwrap_or(false);
    let luid = if valid { d.luid_khr().ok() } else { None };
    let low = luid.map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let high = luid.map(|b| i32::from_le_bytes([b[4], b[5], b[6], b[7]]));
    Some(OpenClIdentity {
        device_uuid: d.uuid_khr().ok().map(hex::encode),
        driver_uuid: d.driver_uuid_khr().ok().map(hex::encode),
        luid_low: low,
        luid_high: high,
        node_mask: if valid { d.node_mask_khr().ok() } else { None },
    })
}
pub fn match_luid(platforms: &[OpenClPlatform], low: u32, high: i32) -> Option<OpenClDevice> {
    let mut matches = platforms.iter().flat_map(|p| p.devices.iter()).filter(|d| {
        d.device_type_raw.is_some_and(|t| t & 4 != 0)
            && d.identity
                .as_ref()
                .is_some_and(|id| id.luid_low == Some(low) && id.luid_high == Some(high))
    });
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(first.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(low: u32, high: i32, kind: u64) -> OpenClDevice {
        OpenClDevice {
            device_type_raw: Some(kind),
            identity: Some(OpenClIdentity {
                luid_low: Some(low),
                luid_high: Some(high),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn platform(devices: Vec<OpenClDevice>) -> OpenClPlatform {
        OpenClPlatform {
            devices,
            ..Default::default()
        }
    }
    #[test]
    fn matches_gpu_luid() {
        assert!(match_luid(&[platform(vec![sample(42, -1, 4)])], 42, -1).is_some());
    }
    #[test]
    fn excludes_cpu_devices() {
        assert!(match_luid(&[platform(vec![sample(42, 0, 2)])], 42, 0).is_none());
    }
    #[test]
    fn rejects_cross_platform_duplicates() {
        assert!(
            match_luid(
                &[
                    platform(vec![sample(42, 0, 4)]),
                    platform(vec![sample(42, 0, 4)])
                ],
                42,
                0
            )
            .is_none()
        );
    }
    #[test]
    fn rejects_wrong_luid() {
        let p = [platform(vec![sample(42, -1, 4)])];
        assert!(match_luid(&p, 43, -1).is_none());
        assert!(match_luid(&p, 42, 0).is_none());
    }
    #[test]
    fn rejects_missing_identity() {
        let d = OpenClDevice {
            device_type_raw: Some(4),
            ..Default::default()
        };
        assert!(match_luid(&[platform(vec![d])], 0, 0).is_none());
    }
}
