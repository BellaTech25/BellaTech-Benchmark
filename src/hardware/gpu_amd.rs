use opencl3::device::Device;
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default)]
pub struct AmdGpuAttributes {
    pub architecture: Option<super::gpu_amd_arch::AmdArchitecture>,
    pub board_name: Option<String>,
    pub gfxip_major: Option<u32>,
    pub gfxip_minor: Option<u32>,
    pub compute_units: Option<u32>,
    pub simd_per_cu: Option<u32>,
    pub simd_width: Option<u32>,
    pub simd_instruction_width: Option<u32>,
    pub wavefront_width: Option<u32>,
    pub memory_channels: Option<u32>,
    pub memory_channel_banks: Option<u32>,
    pub memory_channel_bank_width: Option<u32>,
    pub local_memory_per_cu_raw: Option<u32>,
    pub local_memory_banks: Option<u32>,
    pub async_queues: Option<u32>,
    pub pcie_id: Option<u32>,
}
pub fn detect(d: &Device) -> Option<AmdGpuAttributes> {
    if d.vendor_id().ok() != Some(0x1002) || !d.dev_type().ok().is_some_and(|t| t & 4 != 0) {
        return None;
    }
    let ext = d.extensions().ok()?;
    if !ext
        .split_whitespace()
        .any(|e| e == "cl_amd_device_attribute_query")
    {
        return None;
    }
    let major = d.gfxip_major_amd().ok();
    let minor = d.gfxip_minor_amd().ok();
    Some(AmdGpuAttributes {
        architecture: major
            .zip(minor)
            .and_then(|(a, b)| super::gpu_amd_arch::identify(a, b)),
        board_name: d.board_name_amd().ok().filter(|s| !s.trim().is_empty()),
        gfxip_major: major,
        gfxip_minor: minor,
        compute_units: d.max_compute_units().ok(),
        simd_per_cu: d.simd_per_compute_unit_amd().ok(),
        simd_width: d.simd_width_amd().ok(),
        simd_instruction_width: d.simd_instruction_width_amd().ok(),
        wavefront_width: d.wavefront_width_amd().ok(),
        memory_channels: d.global_mem_channels_amd().ok(),
        memory_channel_banks: d.global_mem_channel_banks_amd().ok(),
        memory_channel_bank_width: d.global_mem_channel_bank_width_amd().ok(),
        local_memory_per_cu_raw: d.local_mem_size_per_compute_unit_amd().ok(),
        local_memory_banks: d.local_mem_banks_amd().ok(),
        async_queues: d.available_async_queues_amd().ok(),
        pcie_id: d.pcie_id_amd().ok(),
    })
}
