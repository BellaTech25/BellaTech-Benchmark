use bellatech_benchmark::updater::{client::check_update, models::UpdateStatus};
fn main() {
    println!("=== BELLATECH UPDATE ENGINE ===");
    println!("Installed version: {}", env!("CARGO_PKG_VERSION"));
    match check_update() {
        Ok(UpdateStatus::UpToDate) => println!("[OK] Application is up to date"),
        Ok(UpdateStatus::NoRelease) => println!("[INFO] No stable release available"),
        Ok(UpdateStatus::Available(r)) => {
            println!("[UPDATE] New version available: {}", r.tag_name)
        }
        Err(e) => {
            eprintln!("[ERROR] {e}");
            std::process::exit(1);
        }
    }
}
