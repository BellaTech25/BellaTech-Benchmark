fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "BellaTech Benchmark");
        res.set("FileDescription", "Hardware Performance Benchmark");
        res.set("CompanyName", "BellaTech Web");
        res.set("LegalCopyright", "Copyright 2026 BellaTech Web");
        res.set("OriginalFilename", "BellaTech-Benchmark.exe");
        res.set("InternalName", "BellaTech Benchmark");
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set(
            "FileVersion",
            concat!(
                env!("CARGO_PKG_VERSION_MAJOR"),
                ".",
                env!("CARGO_PKG_VERSION_MINOR"),
                ".",
                env!("CARGO_PKG_VERSION_PATCH"),
                ".0"
            ),
        );
        if std::path::Path::new("assets/bellatech.ico").exists() {
            res.set_icon("assets/bellatech.ico");
        }
        res.compile().expect("Windows resource compilation failed");
    }
    println!("cargo:rerun-if-changed=assets");
}
