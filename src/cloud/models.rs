use serde::Deserialize;
#[derive(Debug, Clone, Deserialize)]
pub struct HealthResponse {
    pub success: bool,
    pub service: String,
    pub api_version: u32,
    pub score_version: u32,
    pub status: String,
    pub database: String,
    pub timestamp: String,
}
#[derive(Debug, Clone, Deserialize)]
pub struct CloudStats {
    pub benchmarks: u64,
    pub installations: u64,
    pub cpu_models: u64,
    pub highest_score: Option<f64>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct StatsResponse {
    pub success: bool,
    pub score_version: u32,
    pub stats: CloudStats,
}
#[derive(Debug, Clone, Deserialize)]
pub struct RankingEntry {
    pub result_id: String,
    pub cpu_model: String,
    pub physical_cores: u32,
    pub logical_threads: u32,
    pub score: f64,
    pub overall: Option<f64>,
    pub single_core: Option<f64>,
    pub multi_core: Option<f64>,
    pub fp32: Option<f64>,
    pub fp64: Option<f64>,
    pub avx: Option<f64>,
    pub fma: Option<f64>,
    pub memory_read: Option<f64>,
    pub memory_write: Option<f64>,
    pub memory_latency: Option<f64>,
    pub created_at: u64,
    pub rank: u32,
}
#[derive(Debug, Clone, Deserialize)]
pub struct RankingResponse {
    pub success: bool,
    pub category: String,
    pub score_version: u32,
    pub results: Vec<RankingEntry>,
}
#[derive(Deserialize)]
pub struct RegistrationResponse {
    pub success: bool,
    pub installation_id: String,
    pub token: String,
}
#[derive(Debug, Deserialize)]
pub struct UploadResponse {
    pub success: bool,
    pub result_id: String,
    pub hardware_id: String,
    pub duplicate: bool,
    pub score_version: u32,
    pub score: std::collections::BTreeMap<String, Option<f64>>,
    pub result_count: usize,
}
#[derive(Debug, Deserialize)]
pub struct DeleteResponse {
    pub success: bool,
    pub deleted_results: usize,
    pub installation_deleted: bool,
}
