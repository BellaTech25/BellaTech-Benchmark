use super::{client::CloudClient, identity_manager, models::UploadResponse};
use std::{io::Read, path::Path};
pub fn publish(path: &Path) -> Result<UploadResponse, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut report = Vec::new();
    file.take(4194305)
        .read_to_end(&mut report)
        .map_err(|e| e.to_string())?;
    if report.is_empty() || report.len() > 4194304 {
        return Err("Invalid report size".into());
    }
    let document: serde_json::Value =
        serde_json::from_slice(&report).map_err(|_| "Invalid benchmark report")?;
    if document["schema_version"].as_u64() != Some(2)
        || document["data"]["mode"].as_str() != Some("All")
    {
        return Err("Only complete benchmark reports can be published".into());
    }
    let identity = identity_manager::get_or_register()?;
    CloudClient::production()?.upload(&identity, report)
}
