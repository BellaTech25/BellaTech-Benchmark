use super::gpu_amd_arch::AmdArchitecture;
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct AmdCoreCounts {
    pub stream_processors: Option<u32>,
    pub work_group_processors: Option<u32>,
    pub ray_accelerators: Option<u32>,
    pub ai_accelerators: Option<u32>,
}
pub fn resolve(arch: &AmdArchitecture, active_cu: u32) -> Option<AmdCoreCounts> {
    if active_cu == 0 || arch.family != "RDNA" {
        return None;
    }
    let ray = match arch.generation {
        "RDNA 1" => Some(0),
        "RDNA 2" | "RDNA 3" | "RDNA 3.5" | "RDNA 4" => Some(active_cu),
        _ => return None,
    };
    Some(AmdCoreCounts {
        stream_processors: active_cu.checked_mul(64),
        work_group_processors: None,
        ray_accelerators: ray,
        ai_accelerators: None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::gpu_amd_arch::identify;
    #[test]
    fn rdna1() {
        let r = resolve(&identify(10, 1).unwrap(), 40).unwrap();
        assert_eq!(r.stream_processors, Some(2560));
        assert_eq!(r.ray_accelerators, Some(0));
    }
    #[test]
    fn rdna2() {
        let r = resolve(&identify(10, 3).unwrap(), 60).unwrap();
        assert_eq!(r.stream_processors, Some(3840));
        assert_eq!(r.ray_accelerators, Some(60));
    }
    #[test]
    fn rdna3() {
        let r = resolve(&identify(11, 0).unwrap(), 96).unwrap();
        assert_eq!(r.stream_processors, Some(6144));
        assert_eq!(r.ai_accelerators, None);
    }
    #[test]
    fn rdna4() {
        let r = resolve(&identify(12, 0).unwrap(), 64).unwrap();
        assert_eq!(r.stream_processors, Some(4096));
        assert_eq!(r.ray_accelerators, Some(64));
    }
    #[test]
    fn zero_units() {
        assert!(resolve(&identify(11, 0).unwrap(), 0).is_none());
    }
    #[test]
    fn ambiguous_architecture() {
        assert!(resolve(&identify(9, 0).unwrap(), 64).is_none());
    }
    #[test]
    fn overflow() {
        let r = resolve(&identify(11, 0).unwrap(), u32::MAX).unwrap();
        assert_eq!(r.stream_processors, None);
    }
}
