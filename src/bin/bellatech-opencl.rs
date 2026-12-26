fn main() {
    match bellatech_benchmark::hardware::gpu_opencl::detect() {
        Ok(info) => println!("{}", serde_json::to_string_pretty(&info).unwrap()),
        Err(e) => {
            eprintln!("OpenCL detection failed: {e}");
            std::process::exit(1);
        }
    }
}
