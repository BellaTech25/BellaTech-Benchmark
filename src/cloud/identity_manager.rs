use super::{client::CloudClient, identity::InstallationIdentity, vault};
use std::sync::Mutex;
static IDENTITY_LOCK: Mutex<()> = Mutex::new(());
pub fn get_or_register() -> Result<InstallationIdentity, String> {
    let _guard = IDENTITY_LOCK
        .lock()
        .map_err(|_| "Identity lock unavailable")?;
    if let Some(identity) = vault::load()? {
        return Ok(identity);
    }
    let client = CloudClient::production()?;
    let identity = client.register()?;
    vault::save(&identity)?;
    Ok(identity)
}
pub fn delete_data(
    remove_installation: bool,
) -> Result<Option<super::models::DeleteResponse>, String> {
    let _guard = IDENTITY_LOCK
        .lock()
        .map_err(|_| "Identity lock unavailable")?;
    let Some(identity) = vault::load()? else {
        return Ok(None);
    };
    let client = CloudClient::production()?;
    let response = client.delete_data(&identity, remove_installation)?;
    if remove_installation {
        vault::remove().map_err(|e| {
            format!("Cloud identity deleted, but local credential removal failed: {e}")
        })?;
    }
    Ok(Some(response))
}
