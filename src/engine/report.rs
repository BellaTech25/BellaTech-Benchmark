use serde::Serialize;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
pub fn save<T: Serialize>(category: &str, data: &T) -> Result<PathBuf, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    let report = serde_json::json!({"schema_version":2,"application":"BellaTech Benchmark","application_version":env!("CARGO_PKG_VERSION"),"category":category,"timestamp_unix_ms":timestamp.as_millis() as u64,"platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,"data":data});
    let directory = results_directory();
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let path = directory.join(format!(
        "{}-{}-{}.json",
        category,
        timestamp.as_nanos(),
        std::process::id()
    ));
    let content = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path)
}
pub fn results_directory() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("BellaTech").join("Benchmark").join("results"))
        .unwrap_or_else(|| PathBuf::from("results"))
}
