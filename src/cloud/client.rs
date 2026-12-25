use super::models::*;
use reqwest::blocking::Client;
use std::time::Duration;
pub struct CloudClient {
    http: Client,
    base_url: String,
}
impl CloudClient {
    pub fn local() -> Result<Self, String> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("BellaTech-Benchmark/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            base_url: "http://127.0.0.1:8787".into(),
        })
    }
}
impl CloudClient {
    fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.http
            .get(format!("{}{}", self.base_url, path))
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<T>()
            .map_err(|e| e.to_string())
    }
    pub fn health(&self) -> Result<HealthResponse, String> {
        self.get("/v1/health")
    }
    pub fn stats(&self) -> Result<StatsResponse, String> {
        self.get("/v1/stats")
    }
}
impl CloudClient {
    pub fn ranking(&self, category: &str, limit: u32) -> Result<RankingResponse, String> {
        let categories = [
            "overall",
            "single_core",
            "multi_core",
            "fp32",
            "fp64",
            "avx",
            "fma",
            "memory_read",
            "memory_write",
            "memory_latency",
        ];
        if !categories.contains(&category) || !(1..=100).contains(&limit) {
            return Err("Invalid ranking parameters".into());
        }
        self.get(&format!(
            "/v1/ranking?category={}&limit={}",
            category, limit
        ))
    }
}
