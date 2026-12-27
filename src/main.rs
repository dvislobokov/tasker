#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod ui;

fn main() -> anyhow::Result<()> {
    // Let packaging checks exercise the binary without opening a desktop session.
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--version" || arg == "-V")
    {
        println!("Tasker {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    #[cfg(feature = "desktop")]
    ui::run()?;
    Ok(())
}
