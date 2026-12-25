use raw_cpuid::CpuId;
use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct CpuInfo {
    pub vendor: String,
    pub brand: String,
    pub architecture: String,
    pub logical_processors: usize,
    pub sse2: bool,
    pub sse3: bool,
    pub ssse3: bool,
    pub sse41: bool,
    pub sse42: bool,
    pub avx: bool,
    pub avx2: bool,
    pub avx512f: bool,
    pub aes: bool,
    pub fma: bool,
}
impl CpuInfo {
    pub fn detect() -> Self {
        let cpuid = CpuId::new();
        Self {
            vendor: cpuid
                .get_vendor_info()
                .map(|v| v.as_str().to_owned())
                .unwrap_or_else(|| "Unknown".into()),
            brand: cpuid
                .get_processor_brand_string()
                .map(|v| v.as_str().trim().to_owned())
                .unwrap_or_else(|| "Unknown CPU".into()),
            architecture: std::env::consts::ARCH.into(),
            logical_processors: std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            sse2: is_x86_feature_detected!("sse2"),
            sse3: is_x86_feature_detected!("sse3"),
            ssse3: is_x86_feature_detected!("ssse3"),
            sse41: is_x86_feature_detected!("sse4.1"),
            sse42: is_x86_feature_detected!("sse4.2"),
            avx: is_x86_feature_detected!("avx"),
            avx2: is_x86_feature_detected!("avx2"),
            avx512f: is_x86_feature_detected!("avx512f"),
            aes: is_x86_feature_detected!("aes"),
            fma: is_x86_feature_detected!("fma"),
        }
    }
}
