#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod ui;

fn main() -> anyhow::Result<()> {
    #[cfg(feature = "desktop")]
    ui::run()?;
    Ok(())
}
