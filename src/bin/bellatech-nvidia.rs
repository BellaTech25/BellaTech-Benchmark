use bellatech_benchmark::hardware::gpu_nvidia;
fn main() {
    match gpu_nvidia::detect() {
        Ok(info) => println!(
            "{}",
            serde_json::to_string_pretty(&info).expect("Serialization failed")
        ),
        Err(e) => println!("NVIDIA diagnostic: {e}"),
    }
}
