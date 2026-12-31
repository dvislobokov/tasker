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
    #[cfg(windows)]
    if args
        .peek()
        .is_some_and(|arg| arg == tasker::platform::TCP_HELPER)
    {
        std::process::exit(tasker::platform::run_tcp_helper(args.skip(1)));
    }
    #[cfg(windows)]
    if args
        .peek()
        .is_some_and(|arg| arg == tasker::platform::STARTUP_HELPER)
    {
        std::process::exit(tasker::platform::run_startup_helper(args.skip(1)));
    }
    #[cfg(windows)]
    if let Some(mode) = args.peek().and_then(|arg| arg.to_str())
        && matches!(
            mode,
            tasker::platform::shortcut::HOST | tasker::platform::shortcut::REMOVE
        )
    {
        let mode = args.next().unwrap();
        anyhow::ensure!(args.next().is_none(), "Unexpected shortcut arguments");
        return if mode == tasker::platform::shortcut::HOST {
            tasker::platform::shortcut::run()
        } else {
            tasker::platform::shortcut::uninstall()
        };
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
