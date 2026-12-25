use super::models::{GitHubRelease, UpdateStatus};
use semver::Version;
use std::time::Duration;
const RELEASE_URL: &str =
    "https://api.github.com/repos/BellaTech25/BellaTech-Benchmark/releases/latest";
pub fn check_update() -> Result<UpdateStatus, String> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("BellaTech-Benchmark/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| e.to_string())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateStatus::NoRelease);
    }
    let release: GitHubRelease = response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;
    let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    let latest =
        Version::parse(release.tag_name.trim_start_matches("v")).map_err(|e| e.to_string())?;
    if !release.draft && !release.prerelease && latest > current {
        Ok(UpdateStatus::Available(release))
    } else {
        Ok(UpdateStatus::UpToDate)
    }
}
