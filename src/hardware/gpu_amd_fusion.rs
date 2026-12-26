use super::{
    gpu_amd::AmdGpuAttributes, gpu_amd_arch::AmdArchitecture, gpu_amd_vulkan::AmdVulkanAttributes,
};
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default)]
pub struct AmdUnifiedInfo {
    pub architecture: Option<AmdArchitecture>,
    pub core_counts: Option<super::gpu_amd_counts::AmdCoreCounts>,
    pub opencl_available: bool,
    pub vulkan_available: bool,
    pub opencl_compute_units: Option<u32>,
    pub active_compute_units: Option<u32>,
    pub topology_capacity: Option<u32>,
    pub compute_unit_agreement: Option<bool>,
}
fn topology_capacity(a: u32, b: u32, c: u32) -> Option<u32> {
    a.checked_mul(b)?.checked_mul(c).filter(|v| *v > 0)
}
pub fn resolve(
    o: Option<&AmdGpuAttributes>,
    v: Option<&AmdVulkanAttributes>,
) -> Option<AmdUnifiedInfo> {
    if o.is_none() && v.is_none() {
        return None;
    }
    let oc = o.and_then(|x| x.compute_units).filter(|x| *x > 0);
    let active = v.and_then(|x| x.active_compute_units).filter(|x| *x > 0);
    let capacity = v.and_then(|x| x.topology.as_ref()).and_then(|t| {
        topology_capacity(
            t.shader_engines,
            t.shader_arrays_per_engine,
            t.compute_units_per_array,
        )
    });
    let counts = if oc.zip(active).is_some_and(|(a, b)| a != b) {
        None
    } else {
        o.and_then(|x| x.architecture.as_ref())
            .zip(active)
            .and_then(|(arch, cu)| super::gpu_amd_counts::resolve(arch, cu))
    };
    Some(AmdUnifiedInfo {
        core_counts: counts,
        architecture: o.and_then(|x| x.architecture.clone()),
        opencl_available: o.is_some(),
        vulkan_available: v.is_some(),
        opencl_compute_units: oc,
        active_compute_units: active,
        topology_capacity: capacity,
        compute_unit_agreement: oc.zip(active).map(|(a, b)| a == b),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_capacity() {
        assert_eq!(topology_capacity(2, 2, 8), Some(32));
    }
    #[test]
    fn zero_capacity() {
        assert_eq!(topology_capacity(0, 2, 8), None);
    }
    #[test]
    fn overflow() {
        assert_eq!(topology_capacity(u32::MAX, 2, 8), None);
    }
    #[test]
    fn missing_sources() {
        assert!(resolve(None, None).is_none());
    }
}
#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::hardware::gpu_amd_arch::identify;
    fn opencl(cu: u32) -> AmdGpuAttributes {
        AmdGpuAttributes {
            architecture: identify(11, 0),
            compute_units: Some(cu),
            ..Default::default()
        }
    }
    fn vulkan(cu: u32) -> AmdVulkanAttributes {
        AmdVulkanAttributes {
            active_compute_units: Some(cu),
            ..Default::default()
        }
    }
    #[test]
    fn matching_sources() {
        let r = resolve(Some(&opencl(64)), Some(&vulkan(64))).unwrap();
        assert_eq!(r.compute_unit_agreement, Some(true));
        assert_eq!(r.core_counts.unwrap().stream_processors, Some(4096));
    }
    #[test]
    fn conflicting_sources() {
        let r = resolve(Some(&opencl(64)), Some(&vulkan(32))).unwrap();
        assert_eq!(r.compute_unit_agreement, Some(false));
        assert!(r.core_counts.is_none());
    }
    #[test]
    fn opencl_only() {
        let r = resolve(Some(&opencl(64)), None).unwrap();
        assert!(r.opencl_available);
        assert!(!r.vulkan_available);
        assert!(r.core_counts.is_none());
    }
    #[test]
    fn vulkan_only() {
        let r = resolve(None, Some(&vulkan(64))).unwrap();
        assert!(!r.opencl_available);
        assert!(r.vulkan_available);
        assert!(r.core_counts.is_none());
    }
    #[test]
    fn unknown_architecture() {
        let mut o = opencl(64);
        o.architecture = None;
        let r = resolve(Some(&o), Some(&vulkan(64))).unwrap();
        assert!(r.core_counts.is_none());
    }
}
