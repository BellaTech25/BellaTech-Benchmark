use bellatech_benchmark::engine::ranking::{Category, RankingDatabase};
fn main() {
    let db = RankingDatabase::load(bellatech_benchmark::engine::report::results_directory())
        .expect("Unable to load ranking");
    println!("BELLATECH RANKING ENGINE v1");
    println!(
        "Compatible reports: {} | Skipped: {}",
        db.entries.len(),
        db.skipped
    );
    for category in Category::ALL {
        println!("\n=== {} ===", category.label());
        for (i, e) in db.ranked(category).iter().take(10).enumerate() {
            println!(
                "#{} | {} | {:.2} pts",
                i + 1,
                e.score.cpu,
                category.score(&e.score).unwrap()
            );
        }
    }
}
