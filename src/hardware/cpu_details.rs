use raw_cpuid::CpuId;
use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct CacheDetails {
    pub level: u8,
    pub cache_type: String,
    pub size_bytes: u64,
    pub line_size: usize,
    pub associativity: usize,
    pub max_addressable_logical_ids: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct CpuDetails {
    pub family: Option<u8>,
    pub model: Option<u8>,
    pub stepping: Option<u8>,
    pub caches: Vec<CacheDetails>,
}
impl CpuDetails {
    pub fn detect() -> Self {
        let cpuid = CpuId::new();
        let feature = cpuid.get_feature_info();
        let mut caches = Vec::new();
        if let Some(parameters) = cpuid.get_cache_parameters() {
            for cache in parameters {
                let size_bytes = cache.coherency_line_size() as u64
                    * cache.physical_line_partitions() as u64
                    * cache.associativity() as u64
                    * cache.sets() as u64;
                caches.push(CacheDetails {
                    level: cache.level(),
                    cache_type: format!("{:?}", cache.cache_type()),
                    size_bytes,
                    line_size: cache.coherency_line_size(),
                    associativity: cache.associativity(),
                    max_addressable_logical_ids: cache.max_cores_for_cache(),
                });
            }
        }
        Self {
            family: feature.as_ref().map(|f| f.family_id()),
            model: feature.as_ref().map(|f| f.model_id()),
            stepping: feature.as_ref().map(|f| f.stepping_id()),
            caches,
        }
    }
}
