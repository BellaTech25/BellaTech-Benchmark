use bellatech_benchmark::engine::scoring;
fn main() {
    let path = std::env::args().nth(1).expect("Report path required");
    match scoring::load(path) {
        Ok(score) => println!("{}", serde_json::to_string_pretty(&score).unwrap()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
