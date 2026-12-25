#[cfg(all(feature = "resvg", feature = "ico"))]
fn main() {
    let svg = std::fs::read("assets/bellatech.svg").unwrap();
    let tree = resvg::usvg::Tree::from_data(
        &svg,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .unwrap();
    let mut icon = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 24, 32, 48, 64, 96, 128, 256] {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
        let scale = size as f32 / 128.0;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let png = pixmap.encode_png().unwrap();
        if size == 256 {
            std::fs::write("assets/bellatech.png", &png).unwrap();
        }
        let image = ico::IconImage::read_png(std::io::Cursor::new(png)).unwrap();
        icon.add_entry(ico::IconDirEntry::encode(&image).unwrap());
        println!("[OK] {}x{}", size, size);
    }
    icon.write(std::fs::File::create("assets/bellatech.ico").unwrap())
        .unwrap();
    println!("[SUCCESS] BellaTech icon generated");
}
#[cfg(not(all(feature = "resvg", feature = "ico")))]
fn main() {
    eprintln!("Enable resvg and ico features");
}
