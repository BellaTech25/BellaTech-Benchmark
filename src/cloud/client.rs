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
impl CloudClient {
    pub fn production() -> Result<Self, String> {
        let mut client = Self::local()?;
        client.base_url = crate::release::PRODUCTION_API.into();
        Ok(client)
    }
}
impl CloudClient {
    pub fn register(&self) -> Result<super::identity::InstallationIdentity, String> {
        let response = self
            .http
            .post(format!("{}/v1/installations", self.base_url))
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<RegistrationResponse>()
            .map_err(|_| "Invalid registration response".to_string())?;
        if !response.success {
            return Err("Registration failed".into());
        }
        let identity = super::identity::InstallationIdentity {
            installation_id: response.installation_id,
            token: response.token,
        };
        if !identity.validate() {
            return Err("Invalid installation credentials".into());
        }
        Ok(identity)
    }
}
impl CloudClient {
    pub fn upload(
        &self,
        identity: &super::identity::InstallationIdentity,
        report: Vec<u8>,
    ) -> Result<UploadResponse, String> {
        if self.base_url != crate::release::PRODUCTION_API
            || !identity.validate()
            || report.is_empty()
            || report.len() > 4194304
        {
            return Err("Invalid upload parameters".into());
        }
        let response = self
            .http
            .post(format!("{}/v1/results", self.base_url))
            .bearer_auth(&identity.token)
            .header("Content-Type", "application/json")
            .body(report)
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<UploadResponse>()
            .map_err(|_| "Invalid upload response".to_string())?;
        if !response.success || response.score_version != 1 {
            return Err("Incompatible upload response".into());
        }
        Ok(response)
    }
}
impl CloudClient {
    pub fn delete_data(
        &self,
        identity: &super::identity::InstallationIdentity,
        remove_installation: bool,
    ) -> Result<DeleteResponse, String> {
        if self.base_url != crate::release::PRODUCTION_API || !identity.validate() {
            return Err("Invalid deletion parameters".into());
        }
        let path = if remove_installation {
            "/v1/installations/me"
        } else {
            "/v1/results"
        };
        let response = self
            .http
            .delete(format!("{}{}", self.base_url, path))
            .bearer_auth(&identity.token)
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<DeleteResponse>()
            .map_err(|_| "Invalid deletion response".to_string())?;
        if !response.success || response.installation_deleted != remove_installation {
            return Err("Deletion not confirmed".into());
        }
        Ok(response)
    }
}
