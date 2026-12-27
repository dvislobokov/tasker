#[path = "build/locales.rs"]
mod locales;

fn main() {
    locales::generate();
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
