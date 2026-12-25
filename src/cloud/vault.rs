use super::{dpapi, identity::InstallationIdentity};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
};
use zeroize::Zeroizing;
pub fn identity_path() -> Result<PathBuf, String> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?)
            .join("BellaTech")
            .join("Benchmark")
            .join("cloud")
            .join("production")
            .join("identity.dpapi"),
    )
}
pub fn load() -> Result<Option<InstallationIdentity>, String> {
    let path = identity_path()?;
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut encrypted = Vec::new();
    file.take(65537)
        .read_to_end(&mut encrypted)
        .map_err(|e| e.to_string())?;
    if encrypted.len() > 65536 {
        return Err("Invalid credential file size".into());
    }
    let plain = Zeroizing::new(dpapi::unprotect(&encrypted)?);
    let identity: InstallationIdentity =
        serde_json::from_slice(&plain).map_err(|_| "Invalid credential data".to_string())?;
    if !identity.validate() {
        return Err("Invalid stored identity".into());
    }
    Ok(Some(identity))
}
pub fn save(identity: &InstallationIdentity) -> Result<(), String> {
    if !identity.validate() {
        return Err("Invalid identity".into());
    }
    let path = identity_path()?;
    fs::create_dir_all(path.parent().ok_or("Invalid vault path")?).map_err(|e| e.to_string())?;
    let plain = Zeroizing::new(
        serde_json::to_vec(identity).map_err(|_| "Serialization failed".to_string())?,
    );
    let encrypted = dpapi::protect(&plain)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    if let Err(e) = file.write_all(&encrypted).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(e.to_string());
    }
    Ok(())
}
pub(crate) fn remove() -> Result<(), String> {
    match fs::remove_file(identity_path()?) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
