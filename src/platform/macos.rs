use super::{
    launchd::{disabled_jobs, jobs, log_entry, protected_job},
    output,
};
use crate::data::*;
use anyhow::{Context, Result, ensure};
use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

fn domain() -> String {
    format!("gui/{}", unsafe { libc::geteuid() })
}
fn launchctl(args: &[&str]) -> Result<String> {
    output(Command::new("/bin/launchctl").args(args))
}
fn disabled() -> Result<HashSet<String>> {
    Ok(disabled_jobs(&launchctl(&["print-disabled", &domain()])?))
}

pub fn services() -> Result<Vec<Service>> {
    Ok(jobs(
        &launchctl(&["list"])?,
        &domain(),
        disabled().ok().as_ref(),
    ))
}

pub fn service_action(name: &str, action: ServiceAction) -> Result<()> {
    ensure!(!protected_job(name), "Системная служба защищена");
    let target = format!("{}/{name}", domain());
    match action {
        ServiceAction::Start => launchctl(&["kickstart", &target])?,
        ServiceAction::Stop => launchctl(&["stop", name])?,
        ServiceAction::Restart => launchctl(&["kickstart", "-k", &target])?,
        ServiceAction::Automatic(yes) => {
            launchctl(&[if yes { "enable" } else { "disable" }, &target])?
        }
    };
    Ok(())
}

pub fn events(service: Option<&Service>) -> Result<Vec<Event>> {
    let mut cmd = Command::new("/usr/bin/log");
    cmd.args([
        "show",
        "--style",
        "ndjson",
        "--last",
        if service.is_some() { "1h" } else { "1m" },
    ]);
    if let Some(s) = service {
        let label = s.name.replace('\\', "\\\\").replace('"', "\\\"");
        let mut predicate = format!(
            "subsystem == \"{label}\" OR (process == \"launchd\" AND eventMessage CONTAINS[c] \"{label}\")"
        );
        if let Some(pid) = s.pid {
            predicate.push_str(&format!(" OR processID == {pid}"));
        }
        cmd.args(["--predicate", &predicate]);
    }
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let mut recent = VecDeque::with_capacity(200);
    let stream = BufReader::new(
        child
            .stdout
            .take()
            .context("Нет потока системного журнала")?,
    );
    for line in stream.lines().map_while(Result::ok) {
        if let Some(event) = log_entry(&line) {
            if recent.len() == 200 {
                recent.pop_front();
            }
            recent.push_back(event);
        }
    }
    ensure!(
        child.wait()?.success(),
        "macOS не предоставила доступ к журналу"
    );
    Ok(recent.into_iter().rev().collect())
}
pub fn startup() -> Result<Vec<Startup>> {
    let mut list = Vec::new();
    let mut roots = vec![std::path::PathBuf::from("/Library/LaunchAgents")];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(std::path::PathBuf::from(home).join("Library/LaunchAgents"));
    }
    let disabled = disabled()?;
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "plist") {
                continue;
            }
            let Ok(key) = output(
                Command::new("/usr/bin/plutil")
                    .args(["-extract", "Label", "raw", "-o", "-", "--"])
                    .arg(&path),
            ) else {
                continue;
            };
            let key = key.trim().to_owned();
            list.push(Startup {
                name: key.clone(),
                source: "LaunchAgents".into(),
                command: path.to_string_lossy().into_owned(),
                enabled: !disabled.contains(&key),
                editable: !protected_job(&key),
                key,
            });
        }
    }
    Ok(list)
}
pub fn set_startup(item: &Startup, on: bool) -> Result<()> {
    ensure!(
        item.editable && startup()?.contains(item),
        "Элемент автозагрузки изменился или защищён"
    );
    service_action(&item.key, ServiceAction::Automatic(on))
}
