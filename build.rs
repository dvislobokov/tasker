fn main() {
    println!("cargo:rerun-if-changed=assets/tasker.ico");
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
