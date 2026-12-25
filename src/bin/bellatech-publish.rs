use bellatech_benchmark::cloud::publisher;
use std::path::PathBuf;
fn main() -> Result<(), String> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("Missing report path")?);
    println!("BELLATECH SECURE PUBLISHER");
    let result = publisher::publish(&path)?;
    println!("Result ID: {}", result.result_id);
    println!("Duplicate: {}", result.duplicate);
    println!("Validated records: {}", result.result_count);
    println!("BellaScore: {:#?}", result.score);
    println!("Publication successful");
    Ok(())
}
