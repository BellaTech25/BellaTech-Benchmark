use serde::Serialize;
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct NvidiaArchitecture {
    pub name: &'static str,
    pub cuda_cores_per_sm: u32,
}
pub fn identify(major: u32, minor: u32) -> Option<NvidiaArchitecture> {
    let (name, cores) = match (major, minor) {
        (2, 0) => ("Fermi", 32),
        (2, 1) => ("Fermi", 48),
        (3, 0 | 2 | 5 | 7) => ("Kepler", 192),
        (5, 0 | 2 | 3) => ("Maxwell", 128),
        (6, 0) => ("Pascal", 64),
        (6, 1 | 2) => ("Pascal", 128),
        (7, 0 | 2) => ("Volta", 64),
        (7, 5) => ("Turing", 64),
        (8, 0) => ("Ampere", 64),
        (8, 6 | 7) => ("Ampere", 128),
        (8, 9) => ("Ada Lovelace", 128),
        (9, 0) => ("Hopper", 128),
        (12, 0) => ("Blackwell", 128),
        _ => return None,
    };
    Some(NvidiaArchitecture {
        name,
        cuda_cores_per_sm: cores,
    })
}
pub fn cuda_core_count(major: u32, minor: u32, multiprocessors: u32) -> Option<u32> {
    if multiprocessors == 0 {
        return None;
    }
    identify(major, minor)?
        .cuda_cores_per_sm
        .checked_mul(multiprocessors)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ampere() {
        assert_eq!(cuda_core_count(8, 6, 28), Some(3584));
    }
    #[test]
    fn ada() {
        assert_eq!(cuda_core_count(8, 9, 46), Some(5888));
    }
    #[test]
    fn blackwell() {
        assert_eq!(cuda_core_count(12, 0, 84), Some(10752));
    }
    #[test]
    fn unknown() {
        assert_eq!(cuda_core_count(99, 0, 84), None);
    }
    #[test]
    fn overflow() {
        assert_eq!(cuda_core_count(12, 0, u32::MAX), None);
    }
    #[test]
    fn zero_sm() {
        assert_eq!(cuda_core_count(8, 6, 0), None);
    }
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NvidiaCoreCounts {
    pub cuda_cores: Option<u32>,
    pub rt_cores: Option<u32>,
    pub tensor_cores: Option<u32>,
}
pub fn core_counts(name: &str, major: u32, minor: u32, sm: u32) -> NvidiaCoreCounts {
    let model = name.to_ascii_uppercase();
    let geforce_rtx = model.contains("GEFORCE RTX ");
    let (rt, tensor) = if sm == 0 {
        (None, None)
    } else if geforce_rtx {
        match (major, minor) {
            (7, 5) => (Some(sm), sm.checked_mul(8)),
            (8, 6) | (8, 9) | (12, 0) => (Some(sm), sm.checked_mul(4)),
            _ => (None, None),
        }
    } else if model.contains("GEFORCE GTX ") && (major, minor) == (7, 5) {
        (Some(0), Some(0))
    } else {
        (None, None)
    };
    NvidiaCoreCounts {
        cuda_cores: cuda_core_count(major, minor, sm),
        rt_cores: rt,
        tensor_cores: tensor,
    }
}
#[cfg(test)]
mod core_tests {
    use super::*;
    #[test]
    fn rtx_2080() {
        let c = core_counts("NVIDIA GeForce RTX 2080", 7, 5, 46);
        assert_eq!(
            (c.cuda_cores, c.rt_cores, c.tensor_cores),
            (Some(2944), Some(46), Some(368))
        );
    }
    #[test]
    fn rtx_3060() {
        let c = core_counts("NVIDIA GeForce RTX 3060", 8, 6, 28);
        assert_eq!(
            (c.cuda_cores, c.rt_cores, c.tensor_cores),
            (Some(3584), Some(28), Some(112))
        );
    }
    #[test]
    fn rtx_4070() {
        let c = core_counts("NVIDIA GeForce RTX 4070", 8, 9, 46);
        assert_eq!(
            (c.cuda_cores, c.rt_cores, c.tensor_cores),
            (Some(5888), Some(46), Some(184))
        );
    }
    #[test]
    fn rtx_5080() {
        let c = core_counts("NVIDIA GeForce RTX 5080", 12, 0, 84);
        assert_eq!(
            (c.cuda_cores, c.rt_cores, c.tensor_cores),
            (Some(10752), Some(84), Some(336))
        );
    }
    #[test]
    fn gtx_1660() {
        let c = core_counts("NVIDIA GeForce GTX 1660", 7, 5, 22);
        assert_eq!(
            (c.cuda_cores, c.rt_cores, c.tensor_cores),
            (Some(1408), Some(0), Some(0))
        );
    }
    #[test]
    fn unknown_model() {
        let c = core_counts("Unknown GPU", 8, 6, 28);
        assert_eq!((c.rt_cores, c.tensor_cores), (None, None));
    }
}
