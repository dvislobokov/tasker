#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod ui;

fn main() -> anyhow::Result<()> {
    // Let packaging checks exercise the binary without opening a desktop session.
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(windows)]
    if args
        .peek()
        .is_some_and(|arg| arg == tasker::platform::SERVICE_HELPER)
    {
        // The UAC child performs one SCM operation, without opening a second window.
        std::process::exit(tasker::platform::run_service_helper(args.skip(1)));
    }
    while let Some(arg) = args.next() {
        if arg == "--language" {
            let tag = args.next().unwrap_or_default();
            tasker::i18n::select(&tag.to_string_lossy());
        } else if arg == "--version" || arg == "-V" {
            println!("Tasker {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        } else if arg == "--print-language" {
            println!("{}", tasker::i18n::current().code());
            return Ok(());
        }
    }
    #[cfg(feature = "desktop")]
    ui::run()?;
    Ok(())
}
