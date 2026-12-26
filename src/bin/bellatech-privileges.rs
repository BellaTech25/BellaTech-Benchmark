use bellatech_benchmark::monitoring::{elevation::request_elevation, privileges::is_elevated};
fn main() -> Result<(), String> {
    println!("BellaTech Privilege Detection");
    println!("Elevated: {}", is_elevated()?);
    if std::env::args().any(|a| a == "--request-elevation") {
        println!("UAC result: {:?}", request_elevation()?);
    }
    if std::env::args().any(|a| a == "--advanced-monitoring") {
        println!("Advanced Monitoring process");
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
    Ok(())
}
