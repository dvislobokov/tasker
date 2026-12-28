use super::{output, protect_service};
use crate::i18n::text as tr;
use crate::{data::*, prefs::write_atomic};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;

fn parse_units(text: &str) -> Vec<Service> {
    text.split("\n\n")
        .filter_map(|block| {
            let fields = block
                .lines()
                .filter_map(|line| line.split_once('='))
                .collect::<HashMap<_, _>>();
            let name = fields.get("Id")?.to_string();
            let state = match fields.get("ActiveState").copied()? {
                "active" => ServiceState::Running,
                "failed" => ServiceState::Failed,
                "inactive" => ServiceState::Stopped,
                _ => ServiceState::Pending,
            };
            let title = name.trim_end_matches(".service").to_string();
            let description = fields.get("Description").copied().unwrap_or("").to_string();
            let automatic = unit_enabled(fields.get("UnitFileState").copied().unwrap_or(""));
            let pid = fields
                .get("MainPID")
                .and_then(|v| v.parse().ok())
                .filter(|v| *v != 0);
            Some(Service {
                protected: protect_service(&name),
                name,
                title,
                description,
                state,
                automatic,
                pid,
            })
        })
        .collect()
}
fn unit_enabled(state: &str) -> Option<bool> {
    match state {
        "enabled" | "enabled-runtime" => Some(true),
        "disabled" => Some(false),
        _ => None,
    }
}

pub fn services() -> Result<Vec<Service>> {
    let details = output(Command::new("systemctl").args([
        "--no-pager",
        "show",
        "--all",
        "--property=Id,Description,ActiveState,MainPID,UnitFileState",
        "*.service",
    ]))?;
    let mut list = parse_units(&details);
    // Disabled units may have no live representation in the systemd manager.
    if let Ok(files) = output(Command::new("systemctl").args([
        "--no-pager",
        "--no-legend",
        "list-unit-files",
        "--type=service",
    ])) {
        let known = list.iter().map(|s| s.name.clone()).collect::<HashSet<_>>();
        for row in files.lines() {
            let mut cells = row.split_whitespace();
            let (Some(name), Some(state)) = (cells.next(), cells.next()) else {
                continue;
            };
            if !name.ends_with(".service")
                || name.ends_with("@.service")
                || known.contains(name)
                || matches!(state, "alias" | "masked" | "masked-runtime")
            {
                continue;
            }
            list.push(Service {
                name: name.into(),
                title: name.trim_end_matches(".service").into(),
                description: String::new(),
                state: ServiceState::Stopped,
                pid: None,
                automatic: unit_enabled(state),
                protected: protect_service(name),
            });
        }
    }
    Ok(list)
}

fn service_command(name: &str, action: ServiceAction) -> Result<Command> {
    ensure!(
        name.len() > ".service".len()
            && name.ends_with(".service")
            && !protect_service(name)
            && !name.contains(['*', '?', '[', ']', '/'])
            && !name.chars().any(|c| c.is_control() || c.is_whitespace()),
        tr::cannot_modify_service()
    );
    // Let systemd authorize the exact operation through the session's polkit agent.
    let mut command = Command::new("systemctl");
    command.args([
        "--system",
        "--no-pager",
        super::service_verb(action),
        "--",
        name,
    ]);
    Ok(command)
}

pub fn service_action(name: &str, action: ServiceAction) -> Result<()> {
    let mut command = service_command(name, action)?;
    let result = super::run_command(&mut command)?;
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stderr);
        if detail.contains("Interactive authentication required")
            || detail.contains("No authentication agent")
        {
            return super::command_result(&command, result)
                .map(drop)
                .context(tr::polkit_agent_required());
        }
    }
    super::command_result(&command, result).map(drop)
}

fn parse_event(line: &str) -> Option<Event> {
    let obj = serde_json::from_str::<Value>(line).ok()?;
    let millis = obj["__REALTIME_TIMESTAMP"].as_str()?.parse::<i64>().ok()? / 1000;
    let message = match &obj["MESSAGE"] {
        Value::String(s) => s.clone(),
        Value::Array(bytes) => String::from_utf8_lossy(
            &bytes
                .iter()
                .filter_map(|b| u8::try_from(b.as_u64()?).ok())
                .collect::<Vec<_>>(),
        )
        .to_string(),
        _ => return None,
    };
    let pid = obj["_PID"].as_str().and_then(|s| s.parse().ok());
    let source = ["_SYSTEMD_UNIT", "SYSLOG_IDENTIFIER", "_COMM"]
        .iter()
        .find_map(|k| obj[*k].as_str())
        .unwrap_or("systemd")
        .into();
    let level = match obj["PRIORITY"].as_str() {
        Some("0" | "1" | "2" | "3") => Level::Error,
        Some("4") => Level::Warn,
        _ => Level::Info,
    };
    Some(Event {
        source,
        message,
        pid,
        millis,
        level,
    })
}

pub fn events(service: Option<&Service>) -> Result<Vec<Event>> {
    let mut journal = Command::new("journalctl");
    journal.args([
        "--no-pager",
        "--quiet",
        "--reverse",
        "--lines=200",
        "--output=json",
    ]);
    if let Some(unit) = service {
        journal.args(["--unit", &unit.name]);
    }
    Ok(output(&mut journal)?
        .lines()
        .filter_map(parse_event)
        .collect())
}

fn config() -> Result<PathBuf> {
    crate::prefs::config_dir()
        .and_then(|p| p.parent().map(|d| d.join("autostart")))
        .context(tr::startup_dir_missing())
}

fn desktop_fields(text: &str) -> HashMap<&str, &str> {
    text.lines()
        .skip_while(|line| line.trim() != "[Desktop Entry]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter_map(|line| line.split_once('='))
        .collect()
}
pub fn startup() -> Result<Vec<Startup>> {
    let user = config()?;
    let localized_name = format!("Name[{}]", crate::i18n::current().code());
    let system = std::env::var_os("XDG_CONFIG_DIRS")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/etc/xdg".into());
    let dirs = std::iter::once(user.clone()).chain(
        std::env::split_paths(&system)
            .filter(|p| p.is_absolute())
            .map(|p| p.join("autostart")),
    );
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "desktop")
                || !seen.insert(entry.file_name())
                || !path.is_file()
            {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let fields = desktop_fields(&text);
            if fields.is_empty() {
                continue;
            }
            let name = fields
                .get(localized_name.as_str())
                .or_else(|| fields.get("Name"))
                .copied()
                .unwrap_or(tr::application())
                .to_string();
            let command = fields.get("Exec").copied().unwrap_or_default().to_owned();
            let enabled = fields.get("Hidden") != Some(&"true")
                && fields.get("X-GNOME-Autostart-enabled") != Some(&"false");
            let editable = !path.is_symlink() && !command.is_empty() && path.to_str().is_some();
            items.push(Startup {
                name,
                source: if dir == user {
                    tr::user()
                } else {
                    tr::system()
                }
                .into(),
                key: path.to_string_lossy().to_string(),
                command,
                enabled,
                editable,
            });
        }
    }
    Ok(items)
}
fn toggle_desktop(text: &str, enabled: bool) -> String {
    let mut main = false;
    let mut out = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with('[') {
            main = line.trim() == "[Desktop Entry]";
        }
        if main && line.starts_with("Hidden=") {
            continue;
        }
        if main && line.starts_with("X-GNOME-Autostart-enabled=") {
            out.push_str(&format!("X-GNOME-Autostart-enabled={enabled}\n"));
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if line.trim() == "[Desktop Entry]" {
            out.push_str(&format!("Hidden={}\n", !enabled));
        }
    }
    out
}
pub fn set_startup(item: &Startup, on: bool) -> Result<()> {
    ensure!(
        item.editable && startup()?.contains(item),
        tr::startup_changed()
    );
    let dir = config()?;
    std::fs::create_dir_all(&dir)?;
    let source = PathBuf::from(&item.key);
    let dest = dir.join(source.file_name().context(tr::no_filename())?);
    ensure!(source == dest || !dest.exists(), tr::user_entry_exists());
    let text = std::fs::read_to_string(source)?;
    write_atomic(&dest, toggle_desktop(&text, on).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_commands_allow_interactive_polkit_for_one_unit() {
        for (action, verb) in [
            (ServiceAction::Start, "start"),
            (ServiceAction::Stop, "stop"),
            (ServiceAction::Restart, "restart"),
            (ServiceAction::Automatic(true), "enable"),
            (ServiceAction::Automatic(false), "disable"),
        ] {
            let unit = r"example@dev\x2d1.service";
            let command = service_command(unit, action).unwrap();
            assert_eq!(command.get_program(), "systemctl");
            assert!(
                command
                    .get_args()
                    .eq(["--system", "--no-pager", verb, "--", unit])
            );
        }
    }

    #[test]
    fn protected_and_ambiguous_units_never_reach_polkit() {
        for unit in [
            "dbus.service",
            "systemd-logind.service",
            "*.service",
            "a?.service",
            "[ab].service",
            "../example.service",
            "a\nb.service",
            "other.socket",
            ".service",
        ] {
            assert!(
                service_command(unit, ServiceAction::Stop).is_err(),
                "{unit}"
            );
        }
    }

    #[test]
    fn units_preserve_description_and_pid() {
        let rows = parse_units(
            "Id=test.service\nActiveState=active\nDescription=a=b\nUnitFileState=enabled\nMainPID=4\n\nId=other.service\nActiveState=failed\nMainPID=0\n",
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].pid, Some(4));
        assert_eq!(rows[0].description, "a=b");
        assert_eq!(rows[1].state, ServiceState::Failed);
        assert!(rows[1].pid.is_none());
    }
    #[test]
    fn journal_parses_timestamp_level_and_utf8() {
        let event=parse_event(r#"{"MESSAGE":"Сообщение","__REALTIME_TIMESTAMP":"1234567890","PRIORITY":"3","_PID":"18"}"#).unwrap();
        assert_eq!(event.millis, 1234567);
        assert_eq!(event.level, Level::Error);
        assert_eq!(event.message, "Сообщение");
    }
    #[test]
    fn desktop_toggle_preserves_actions() {
        let text = "[Desktop Entry]\nName=Код\nExec=code %U\nX-GNOME-Autostart-enabled=true\n[Desktop Action Two]\nHidden=true\n";
        let on = toggle_desktop(&toggle_desktop(text, false), true);
        assert_eq!(desktop_fields(&on)["Hidden"], "false");
        assert!(on.contains("Exec=code %U"));
        assert!(on.ends_with("[Desktop Action Two]\nHidden=true\n"));
    }
}
