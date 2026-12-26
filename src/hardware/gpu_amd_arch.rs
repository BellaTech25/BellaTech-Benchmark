use serde::Serialize;
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AmdArchitecture {
    pub family: &'static str,
    pub generation: &'static str,
}
pub fn identify(major: u32, minor: u32) -> Option<AmdArchitecture> {
    let (family, generation) = match (major, minor) {
        (6, _) => ("GCN", "GCN 1"),
        (7, _) => ("GCN", "GCN 2"),
        (8, _) => ("GCN", "GCN 3/4"),
        (9, _) => ("GCN/CDNA", "GFX9"),
        (10, 1) => ("RDNA", "RDNA 1"),
        (10, 3) => ("RDNA", "RDNA 2"),
        (11, 0) => ("RDNA", "RDNA 3"),
        (11, 5) => ("RDNA", "RDNA 3.5"),
        (12, 0) => ("RDNA", "RDNA 4"),
        _ => return None,
    };
    Some(AmdArchitecture { family, generation })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rdna2() {
        assert_eq!(identify(10, 3).unwrap().generation, "RDNA 2");
    }
    #[test]
    fn rdna3() {
        assert_eq!(identify(11, 0).unwrap().generation, "RDNA 3");
    }
    #[test]
    fn rdna4() {
        assert_eq!(identify(12, 0).unwrap().generation, "RDNA 4");
    }
    #[test]
    fn unknown() {
        assert!(identify(99, 0).is_none());
        assert!(identify(10, 9).is_none());
    }
}
