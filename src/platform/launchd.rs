//! Parse macOS command output separately from the launchctl and log invocations.
use crate::data::{Event, Level, Service, ServiceState};
use crate::i18n::text as tr;
use chrono::DateTime;
use serde_json::Value;
use std::collections::HashSet;

#[cfg(unix)]
pub(super) mod control;

pub(super) fn disabled_jobs(text: &str) -> HashSet<String> {
    text.lines()
        .filter_map(|line| {
            let (name, state) = line.split_once("=>")?;
            matches!(state.trim(), "disabled" | "true")
                .then(|| name.trim().trim_matches('"').to_owned())
        })
        .collect()
}

pub(super) fn protected_job(name: &str) -> bool {
    name.starts_with("com.apple.")
        || name.starts_with("application.")
        || name.starts_with('-')
        || name.contains('/')
        || name.chars().any(char::is_control)
        || name.trim().is_empty()
}

pub(super) fn jobs(text: &str, domain: &str, disabled: Option<&HashSet<String>>) -> Vec<Service> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t').map(str::trim);
            let (pid, code, label) = (fields.next()?, fields.next()?, fields.next()?);
            if label.is_empty() || pid == "PID" {
                return None;
            }
            let pid = match pid {
                "-" => None,
                value => Some(value.parse::<u32>().ok()?),
            };
            let state = match (pid, code) {
                (Some(_), _) => ServiceState::Running,
                (None, "0" | "-") => ServiceState::Stopped,
                _ => ServiceState::Failed,
            };
            Some(Service {
                name: label.into(),
                title: label.into(),
                description: tr::launchd_exit(domain, code),
                state,
                pid,
                automatic: disabled.map(|d| !d.contains(label)),
                protected: protected_job(label),
            })
        })
        .collect()
}

pub(super) fn log_entry(line: &str) -> Option<Event> {
    let obj = serde_json::from_str::<Value>(line).ok()?;
    let time = obj["timestamp"].as_str()?;
    let date = DateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S%.f%z")
        .or_else(|_| DateTime::parse_from_rfc3339(time))
        .ok()?;
    let level = match obj["messageType"].as_str() {
        Some("Error" | "Fault" | "error" | "fault") => Level::Error,
        Some("Warning" | "warning") => Level::Warn,
        _ => Level::Info,
    };
    let source = obj["processImagePath"]
        .as_str()
        .and_then(|v| v.rsplit('/').next())
        .filter(|s| !s.is_empty())
        .or_else(|| obj["subsystem"].as_str())
        .unwrap_or("macOS")
        .into();
    Some(Event {
        source,
        message: obj["eventMessage"].as_str()?.to_owned(),
        pid: obj["processID"].as_u64().and_then(|v| v.try_into().ok()),
        millis: date.timestamp_millis(),
        level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_respects_disabled_overrides_and_protected_labels() {
        let overrides = disabled_jobs(
            "disabled services = {\n  \"org.example.job\" => disabled\n  \"com.apple.test\" => enabled\n}",
        );
        let text = "PID\tStatus\tLabel\n42\t0\tcom.apple.test\n-\t-9\torg.example.job\n-\t0\torg.example.other\n";
        let rows = jobs(text, "gui/501", Some(&overrides));
        assert_eq!(rows.len(), 3);
        assert!(rows[0].protected);
        assert_eq!(rows[0].pid, Some(42));
        assert_eq!(rows[0].state, ServiceState::Running);
        assert_eq!(rows[1].state, ServiceState::Failed);
        assert_eq!(rows[1].automatic, Some(false));
        assert_eq!(rows[2].state, ServiceState::Stopped);
        assert_eq!(rows[2].automatic, Some(true));
        assert!(jobs(text, "gui/501", None)[1].automatic.is_none());
        assert!(protected_job("gui/501/another.job"));
    }

    #[test]
    fn unified_log_reads_local_time_and_skips_metadata() {
        let row = log_entry(r#"{"timestamp":"1970-01-01 03:00:01.234000+0300","messageType":"Fault","processID":57,"processImagePath":"/usr/bin/example","eventMessage":"Тест"}"#).unwrap();
        assert_eq!(row.millis, 1234);
        assert_eq!(row.level, Level::Error);
        assert_eq!(row.source, "example");
        assert_eq!(row.pid, Some(57));
        assert_eq!(row.message, "Тест");
        assert!(log_entry(r#"{"eventType":"stateEvent"}"#).is_none());
    }
}
