fn main() {
    let drivers =
        bellatech_benchmark::hardware::gpu_driver::detect().expect("GPU driver detection failed");
    println!("{}", serde_json::to_string_pretty(&drivers).unwrap());
}
