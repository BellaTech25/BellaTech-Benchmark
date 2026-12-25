use bellatech_benchmark::cloud::{identity_manager, vault};
fn main() -> Result<(), String> {
    println!("BELLATECH SECURE IDENTITY");
    let existing = vault::load()?.is_some();
    let identity = identity_manager::get_or_register()?;
    println!("Installation ID: {}", identity.installation_id);
    println!(
        "Identity source: {}",
        if existing {
            "Encrypted local vault"
        } else {
            "Production registration"
        }
    );
    println!("Credential protection: Windows DPAPI");
    println!("Vault: {}", vault::identity_path()?.display());
    println!("Status: OK");
    Ok(())
}
