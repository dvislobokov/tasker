use crate::data::*;
use crate::i18n::text as tr;
use anyhow::{Context, Result, ensure};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(any(test, target_os = "macos"))]
mod launchd;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

// Prevent a queued suspension from taking effect after the last window has
// released the processes it owns. The worker checks this under the pause lock.
static EXITING: AtomicBool = AtomicBool::new(false);

pub fn shutdown() {
    EXITING.store(true, Ordering::Release);
    resume_owned();
}

fn check_action(action: ProcessAction) -> Result<()> {
    ensure!(
        action == ProcessAction::Resume || !EXITING.load(Ordering::Acquire),
        tr::shutting_down()
    );
    Ok(())
}

#[derive(Default)]
pub struct ProcessFacts {
    pub windows: HashSet<u32>,
    pub threads: HashMap<u32, usize>,
    pub paused: HashSet<ProcessKey>,
    pub counters: HashMap<u32, ProcessCounters>,
}

/// Optional per-OS counters available even when individual programs cannot be opened.
pub struct ProcessCounters {
    pub creation: u64,
    pub cpu_100ns: u64,
    pub memory: u64,
    pub read: u64,
    pub written: u64,
}

/// Avoid command interpreters. Paths from the native file chooser remain one argument.
pub fn launch(program: &str) -> Result<u32> {
    let program = program.trim().trim_matches('"');
    ensure!(
        !program.is_empty() && !program.contains(['\n', '\r', '\0']),
        tr::specify_executable()
    );
    let path = Path::new(program);
    #[cfg(windows)]
    if let Some(ext) = path.extension() {
        ensure!(
            ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("com"),
            tr::select_executable()
        );
    }
    #[cfg(target_os = "macos")]
    let mut command = if path.extension().is_some_and(|s| s == "app") {
        let mut open = Command::new("/usr/bin/open");
        open.arg(path);
        open
    } else {
        Command::new(path)
    };
    #[cfg(not(target_os = "macos"))]
    let mut command = Command::new(path);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context(tr::program_failed())?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}

#[cfg(unix)]
pub(crate) fn output(command: &mut Command) -> Result<String> {
    let result = run_command(command)?;
    command_result(command, result)
}

#[cfg(unix)]
fn run_command(command: &mut Command) -> Result<std::process::Output> {
    command
        .stdin(Stdio::null())
        .output()
        .with_context(|| tr::launch_failed(command.get_program().to_string_lossy()))
}

#[cfg(unix)]
fn command_result(command: &Command, result: std::process::Output) -> Result<String> {
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stderr)
            .trim()
            .chars()
            .take(500)
            .collect::<String>();
        anyhow::bail!(
            "{}",
            if detail.is_empty() {
                tr::command_exited(command.get_program().to_string_lossy(), result.status)
            } else {
                detail
            }
        );
    }
    Ok(String::from_utf8_lossy(&result.stdout)
        .trim_start_matches('\u{feff}')
        .to_owned())
}

#[cfg(any(windows, target_os = "linux"))]
fn service_verb(action: ServiceAction) -> &'static str {
    match action {
        ServiceAction::Start => "start",
        ServiceAction::Stop => "stop",
        ServiceAction::Restart => "restart",
        ServiceAction::Automatic(true) => "enable",
        ServiceAction::Automatic(false) => "disable",
    }
}

pub fn protect_service(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "rpcss"
            | "dcomlaunch"
            | "rpceptmapper"
            | "lsm"
            | "plugplay"
            | "power"
            | "eventlog"
            | "samss"
            | "winmgmt"
            | "brokerinfrastructure"
            | "systemeventsbroker"
            | "schedule"
            | "profsvc"
            | "windefend"
            | "mpssvc"
            | "dbus.service"
            | "systemd-journald.service"
            | "systemd-logind.service"
            | "systemd-udevd.service"
            | "systemd-networkd.service"
            | "display-manager.service"
    )
}

pub fn critical_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "system"
            | "registry"
            | "secure system"
            | "smss.exe"
            | "csrss.exe"
            | "services.exe"
            | "winlogon.exe"
            | "wininit.exe"
            | "lsass.exe"
            | "dwm.exe"
            | "fontdrvhost.exe"
            | "sihost.exe"
            | "systemd"
            | "launchd"
            | "kernel_task"
            | "windowserver"
            | "loginwindow"
            | "gnome-shell"
            | "kwin_wayland"
            | "xorg"
            | "dbus-daemon"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protected_targets_and_invalid_launch() {
        assert!(protect_service("RpcSs") && protect_service("dbus.service"));
        assert!(critical_name("LSASS.EXE") && critical_name("WindowServer"));
        assert!(launch("  ").is_err() && launch("abc\n123").is_err());
    }
}
