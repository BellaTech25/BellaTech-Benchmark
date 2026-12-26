use ash::{Instance, vk};
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default)]
pub struct AmdShaderTopology {
    pub shader_engines: u32,
    pub shader_arrays_per_engine: u32,
    pub compute_units_per_array: u32,
    pub simd_per_cu: u32,
    pub wavefronts_per_simd: u32,
    pub wavefront_size: u32,
    pub sgprs_per_simd: u32,
    pub vgprs_per_simd: u32,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct AmdRegisterLimits {
    pub min_sgpr: u32,
    pub max_sgpr: u32,
    pub sgpr_granularity: u32,
    pub min_vgpr: u32,
    pub max_vgpr: u32,
    pub vgpr_granularity: u32,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct AmdVulkanAttributes {
    pub topology: Option<AmdShaderTopology>,
    pub registers: Option<AmdRegisterLimits>,
    pub active_compute_units: Option<u32>,
    pub shader_core_features_raw: Option<u32>,
}
pub fn detect(
    instance: &Instance,
    device: vk::PhysicalDevice,
    vendor: u32,
    api: u32,
    extensions: &[String],
) -> Option<AmdVulkanAttributes> {
    if vendor != 0x1002 || api < vk::API_VERSION_1_1 {
        return None;
    }
    let v1 = extensions
        .iter()
        .any(|e| e == "VK_AMD_shader_core_properties");
    let v2 = extensions
        .iter()
        .any(|e| e == "VK_AMD_shader_core_properties2");
    if !v1 && !v2 {
        return None;
    }
    let mut result = AmdVulkanAttributes::default();
    if v1 {
        let mut p = vk::PhysicalDeviceShaderCorePropertiesAMD::default();
        let mut props = vk::PhysicalDeviceProperties2::default().push_next(&mut p);
        unsafe {
            instance.get_physical_device_properties2(device, &mut props);
        }
        result.topology = Some(AmdShaderTopology {
            shader_engines: p.shader_engine_count,
            shader_arrays_per_engine: p.shader_arrays_per_engine_count,
            compute_units_per_array: p.compute_units_per_shader_array,
            simd_per_cu: p.simd_per_compute_unit,
            wavefronts_per_simd: p.wavefronts_per_simd,
            wavefront_size: p.wavefront_size,
            sgprs_per_simd: p.sgprs_per_simd,
            vgprs_per_simd: p.vgprs_per_simd,
        });
        result.registers = Some(AmdRegisterLimits {
            min_sgpr: p.min_sgpr_allocation,
            max_sgpr: p.max_sgpr_allocation,
            sgpr_granularity: p.sgpr_allocation_granularity,
            min_vgpr: p.min_vgpr_allocation,
            max_vgpr: p.max_vgpr_allocation,
            vgpr_granularity: p.vgpr_allocation_granularity,
        });
    }
    if v2 {
        let mut p = vk::PhysicalDeviceShaderCoreProperties2AMD::default();
        let mut props = vk::PhysicalDeviceProperties2::default().push_next(&mut p);
        unsafe {
            instance.get_physical_device_properties2(device, &mut props);
        }
        result.active_compute_units = Some(p.active_compute_unit_count).filter(|v| *v > 0);
        result.shader_core_features_raw = Some(p.shader_core_features.as_raw());
    }
    Some(result)
}
