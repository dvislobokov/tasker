#[path = "src/icon_contrast.rs"]
mod icon_contrast;
#[path = "build/locales.rs"]
mod locales;

fn classify_logos() {
    let mut names = Vec::new();
    for entry in std::fs::read_dir("assets/apps").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "png") {
            continue;
        }
        let input = std::io::BufReader::new(std::fs::File::open(&path).unwrap());
        let mut decoder = png::Decoder::new(input);
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        if info.color_type == png::ColorType::Rgba
            && icon_contrast::needs_light_background(&pixels[..info.buffer_size()])
        {
            names.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    names.sort_unstable();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("dark_logos.rs"), format!("&{names:?}")).unwrap();
}

fn main() {
    locales::generate();
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        classify_logos();
    }
    // include_dir! embeds the entire tree. Rebuild when icons are added or replaced.
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=Cargo.toml");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/tasker.ico")
            .set("ProductName", "Tasker")
            .set("FileDescription", "Tasker")
            .compile()
            .expect("Windows SDK resource compiler is required to embed Tasker's icon");
    }
}
