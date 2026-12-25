use bellatech_benchmark::cloud::client::CloudClient;
fn main() -> Result<(), String> {
    let client = CloudClient::production()?;
    let health = client.health()?;
    println!("BELLATECH CLOUD CLIENT");
    println!("Server: {} | Database: {}", health.status, health.database);
    println!("\nGLOBAL HARDWARE LEADERBOARD");
    for entry in client.ranking("overall", 50)?.results {
        println!("#{} | {} | {:.2}", entry.rank, entry.cpu_model, entry.score);
    }
    Ok(())
}
