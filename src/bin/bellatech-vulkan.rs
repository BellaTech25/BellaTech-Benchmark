fn main() {
    let info =
        bellatech_benchmark::hardware::gpu_vulkan::detect().expect("Vulkan detection failed");
    println!("{}", serde_json::to_string_pretty(&info).unwrap());
}
