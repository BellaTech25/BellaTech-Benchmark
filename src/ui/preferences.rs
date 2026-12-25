use super::localization::Language;
use std::path::PathBuf;
fn settings_path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("BellaTech")
            .join("Benchmark")
            .join("settings.json"),
    )
}
pub fn load_language() -> Language {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
pub fn save_language(language: Language) -> Result<(), String> {
    let p = settings_path().ok_or("LOCALAPPDATA unavailable")?;
    let parent = p.parent().ok_or("Invalid settings path")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let data = serde_json::to_string_pretty(&language).map_err(|e| e.to_string())?;
    std::fs::write(p, data).map_err(|e| e.to_string())
}
pub fn load_auto_update() -> bool {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p.with_file_name("auto-update.json")).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(true)
}
pub fn save_auto_update(enabled: bool) -> Result<(), String> {
    let p = settings_path()
        .ok_or("LOCALAPPDATA unavailable")?
        .with_file_name("auto-update.json");
    std::fs::create_dir_all(p.parent().ok_or("Invalid settings path")?)
        .map_err(|e| e.to_string())?;
    std::fs::write(p, enabled.to_string()).map_err(|e| e.to_string())
}
pub fn load_auto_publish() -> bool {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p.with_file_name("auto-publish.json")).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(true)
}
pub fn save_auto_publish(enabled: bool) -> Result<(), String> {
    let p = settings_path()
        .ok_or("LOCALAPPDATA unavailable")?
        .with_file_name("auto-publish.json");
    std::fs::create_dir_all(p.parent().ok_or("Invalid settings path")?)
        .map_err(|e| e.to_string())?;
    std::fs::write(p, enabled.to_string()).map_err(|e| e.to_string())
}
