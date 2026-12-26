fn main() {
    match bellatech_benchmark::hardware::gpu_opengl::detect() {
        Ok(info) => println!("{}", serde_json::to_string_pretty(&info).unwrap()),
        Err(e) => {
            eprintln!("OpenGL detection failed: {e}");
            std::process::exit(1);
        }
    }
}
