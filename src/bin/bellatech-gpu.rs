use bellatech_benchmark::hardware::gpu;
fn main() {
    let devices = gpu::detect_inventory().expect("GPU detection failed");
    println!(
        "{}",
        serde_json::to_string_pretty(&devices).expect("JSON serialization failed")
    );
}
