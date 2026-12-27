use super::{ProcessFacts, critical_name};
use crate::data::{Kind, ProcessAction, ProcessKey};
use crate::i18n::text as tr;
use anyhow::{Result, ensure};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

static PAUSED: LazyLock<Mutex<HashSet<ProcessKey>>> = LazyLock::new(Default::default);

pub fn resume_owned() {
    let keys = std::mem::take(&mut *PAUSED.lock().unwrap_or_else(|e| e.into_inner()));
    for key in keys {
        let _ = process_action(key, ProcessAction::Resume);
    }
}

pub fn owner(p: &Process) -> Option<String> {
    p.user_id().map(|id| (**id).to_string())
}

pub fn kind(p: &Process, _owner: &str, _facts: &ProcessFacts) -> Kind {
    if p.user_id().is_none_or(|id| **id < 500) || p.pid().as_u32() == 1 {
        return Kind::System;
    }
    let name = p.name().to_string_lossy();
    if p.exe()
        .is_some_and(|s| s.to_string_lossy().contains(".app/Contents/MacOS/"))
        || matches!(
            name.as_ref(),
            "tasker"
                | "gnome-terminal-"
                | "konsole"
                | "nautilus"
                | "dolphin"
                | "kitty"
                | "alacritty"
                | "gedit"
        )
        || crate::monitor::app_identity(&name)
            .or_else(|| crate::monitor::app_identity(p.exe()?.to_str()?))
            .is_some_and(|(_, icon)| {
                crate::monitor::is_browser_icon(icon)
                    || matches!(
                        icon,
                        "thunderbird"
                            | "signal"
                            | "teams"
                            | "slack"
                            | "code"
                            | "codium"
                            | "cursor"
                            | "zed"
                            | "sublime"
                            | "pycharm"
                            | "goland"
                            | "rustrover"
                            | "webstorm"
                            | "phpstorm"
                            | "datagrip"
                            | "clion"
                            | "rubymine"
                            | "rider"
                            | "androidstudio"
                            | "telegram"
                            | "discord"
                            | "spotify"
                            | "libreoffice"
                            | "onlyoffice"
                            | "obsidian"
                            | "postman"
                            | "dbeaver"
                            | "obs"
                            | "blender"
                            | "inkscape"
                            | "gimp"
                            | "krita"
                            | "vlc"
                            | "steam"
                            | "idea"
                            | "zoom"
                            | "figma"
                            | "windsurf"
                            | "antigravity"
                            | "lapce"
                            | "kate"
                            | "atom"
                            | "netbeans"
                            | "eclipse"
                            | "fleet"
                            | "godot"
                            | "gamemaker"
                            | "unity"
                            | "unreal"
                            | "kdenlive"
                            | "shotcut"
                            | "handbrake"
                    )
            })
    {
        Kind::App
    } else {
        Kind::Background
    }
}
pub fn protected(p: &Process) -> bool {
    p.pid().as_u32() <= 1
        || p.pid().as_u32() == std::process::id()
        || p.start_time() == 0
        || p.user_id()
            .is_none_or(|id| **id != unsafe { libc::geteuid() })
        || critical_name(&p.name().to_string_lossy())
}
pub fn process_facts() -> ProcessFacts {
    let mut facts = ProcessFacts::default();
    #[cfg(target_os = "linux")]
    if let Ok(files) = std::fs::read_dir("/proc") {
        for f in files.flatten() {
            let Some(pid) = f.file_name().to_str().and_then(|v| v.parse::<u32>().ok()) else {
                continue;
            };
            let Ok(stat) = std::fs::read_to_string(f.path().join("stat")) else {
                continue;
            };
            // Field 2 is a parenthesized name which can itself contain spaces and ')'.
            if let Some(count) = stat
                .rsplit_once(')')
                .and_then(|(_, v)| v.split_ascii_whitespace().nth(17))
                .and_then(|v| v.parse().ok())
            {
                facts.threads.insert(pid, count);
            }
        }
    }
    facts.paused = PAUSED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    facts
}
pub fn process_action(key: ProcessKey, action: ProcessAction) -> Result<()> {
    let mut sys = System::new()?;
    let pid = Pid::from_u32(key.pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing()
            .with_user(UpdateKind::Always)
            .without_tasks(),
    );
    let Some(p) = sys.process(pid) else {
        anyhow::bail!(tr::already_exited())
    };
    ensure!(
        p.start_time() == key.started && !protected(p),
        tr::process_identity_changed()
    );
    let signal = match action {
        ProcessAction::Suspend => Signal::Stop,
        ProcessAction::Resume => Signal::Continue,
        ProcessAction::Terminate => Signal::Term,
    };
    let mut held = PAUSED.lock().unwrap_or_else(|e| e.into_inner());
    super::check_action(action)?;
    ensure!(p.kill_with(signal) == Some(true), tr::signal_failed());
    if action == ProcessAction::Suspend {
        held.insert(key);
    } else if held.remove(&key) && action == ProcessAction::Terminate {
        // SIGTERM is pending while a process is stopped.
        p.kill_with(Signal::Continue);
    }
    Ok(())
}
