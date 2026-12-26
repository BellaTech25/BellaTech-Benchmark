use bellatech_benchmark::hardware::ram;
fn main() {
    let info = ram::detect().expect("Memory detection failed");
    println!(
        "{}",
        serde_json::to_string_pretty(&info).expect("Serialization failed")
    );
}
