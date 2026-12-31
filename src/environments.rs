//! Optional Docker and WSL tools. Queries are only started by the Environments
//! page; guest PIDs are never passed to host process controls.
use crate::{i18n::text as tr, probe};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Backend {
    #[default]
    Docker,
    #[cfg(windows)]
    Wsl,
}

impl Backend {
    pub const ALL: &'static [(Self, &'static str)] = &[
        (Self::Docker, "Docker"),
        #[cfg(windows)]
        (Self::Wsl, "WSL"),
    ];
}

#[derive(Clone, Debug)]
pub struct Environment {
    pub backend: Backend,
    pub id: String,
    pub name: String,
    pub project: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub ports: String,
    pub cpu: Option<String>,
    pub memory: Option<String>,
}

impl Environment {
    pub fn running(&self) -> bool {
        self.state == "running"
    }

    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || [
                &self.name,
                &self.id,
                &self.image,
                &self.project,
                &self.ports,
                &self.status,
                &self.state,
            ]
            .iter()
            .any(|field| field.to_lowercase().contains(query))
    }
}

#[derive(Debug, Default)]
pub struct Inventory {
    pub entries: Vec<Environment>,
    pub stats_missing: bool,
}

#[derive(Debug)]
pub struct GuestProcess {
    pub pid: u32,
    pub owner: String,
    pub cpu: Option<f32>,
    pub memory: u64,
    pub name: String,
}

#[derive(Debug)]
pub struct Details {
    pub processes: Vec<GuestProcess>,
    pub listeners: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Start,
    Stop,
    Restart,
}

fn docker() -> Command {
    #[cfg(target_os = "macos")]
    for path in [
        "/usr/local/bin/docker",
        "/opt/homebrew/bin/docker",
        "/Applications/Docker.app/Contents/Resources/bin/docker",
    ] {
        if std::path::Path::new(path).is_file() {
            return Command::new(path);
        }
    }
    Command::new("docker")
}

fn validate(id: &str) -> Result<()> {
    ensure!(
        id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        tr::docker_invalid()
    );
    Ok(())
}

pub fn operate(id: &str, operation: Operation) -> Result<()> {
    validate(id)?;
    let verb = match operation {
        Operation::Start => "start",
        Operation::Stop => "stop",
        Operation::Restart => "restart",
    };
    probe::text(docker().args(["container", verb, id]), 45)?;
    Ok(())
}

// Ask Docker for only the fields we display; do not retain commands, environment
// variables or arbitrary container labels. json escapes quotes and newlines.
const FORMAT: &str = r#"[{{json .ID}},{{json .Names}},{{json .Image}},{{json .State}},{{json .Status}},{{json .Ports}},{{json (.Label "com.docker.compose.project")}}]"#;

fn parse_docker(rows: &str) -> Result<Vec<Environment>> {
    rows.lines()
        .filter(|s| !s.trim().is_empty())
        .map(|row| {
            let [id, name, image, state, status, ports, project] =
                serde_json::from_str::<[String; 7]>(row)?;
            validate(&id)?;
            Ok(Environment {
                backend: Backend::Docker,
                id,
                name,
                image,
                state,
                status,
                ports,
                project,
                cpu: None,
                memory: None,
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct Stats {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "CPUPerc")]
    cpu: String,
    #[serde(rename = "MemUsage")]
    memory: String,
}

fn merge_stats(entries: &mut [Environment], stats: &str) {
    for values in stats
        .lines()
        .filter_map(|line| serde_json::from_str::<Stats>(line).ok())
    {
        // docker stats can abbreviate .ID even with --no-trunc on older CLIs.
        if values.id.len() < 12 {
            continue;
        }
        let mut candidates = entries
            .iter_mut()
            .filter(|e| e.running() && e.id.starts_with(&values.id));
        if let Some(item) = candidates.next()
            && candidates.next().is_none()
        {
            if values.cpu.ends_with('%') {
                item.cpu = Some(values.cpu);
            }
            if let Some((used, _)) = values.memory.split_once('/') {
                item.memory = Some(used.trim().to_owned());
            }
        }
    }
}

pub fn list(backend: Backend) -> Result<Inventory> {
    let mut list = Inventory::default();
    match backend {
        Backend::Docker => {
            let rows = probe::text(
                docker().args(["container", "ls", "--all", "--no-trunc", "--format", FORMAT]),
                8,
            )?;
            list.entries = parse_docker(&rows)?;
            if list.entries.iter().any(Environment::running) {
                if let Ok(stats) = probe::text(
                    docker().args([
                        "stats",
                        "--no-stream",
                        "--no-trunc",
                        "--format",
                        "{{json .}}",
                    ]),
                    8,
                ) {
                    merge_stats(&mut list.entries, &stats);
                }
                list.stats_missing = list.entries.iter().any(|e| e.running() && e.cpu.is_none());
            }
        }
        #[cfg(windows)]
        Backend::Wsl => {
            let all = probe::text(wsl().args(["--list", "--quiet"]), 6)?;
            let active = running_distributions()?;
            list.entries = distributions(&all, &active);
        }
    }
    list.entries
        .sort_by_cached_key(|e| (!e.running(), e.name.to_lowercase()));
    Ok(list)
}

#[cfg(windows)]
fn wsl() -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Command::new(
        std::path::PathBuf::from(root)
            .join("System32")
            .join("wsl.exe"),
    )
}

#[cfg(windows)]
fn running_distributions() -> Result<String> {
    probe::text(wsl().args(["--list", "--running", "--quiet"]), 6)
}

#[cfg(windows)]
fn distributions(all: &str, active: &str) -> Vec<Environment> {
    all.lines()
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.starts_with('-'))
        .map(|name| {
            let running = active.lines().any(|s| s.trim() == name);
            Environment {
                backend: Backend::Wsl,
                id: name.to_string(),
                name: name.to_string(),
                state: if running { "running" } else { "stopped" }.to_owned(),
                status: if running {
                    tr::running()
                } else {
                    tr::stopped()
                }
                .to_owned(),
                project: String::new(),
                image: String::new(),
                ports: String::new(),
                cpu: None,
                memory: None,
            }
        })
        .collect()
}

const COLUMNS: &str = "pid,user,pcpu,rss,comm";

fn resident_bytes(value: &str) -> Option<u64> {
    // procps prints KiB. BusyBox scales larger values to fit its RSS field.
    let (value, units) = match value.as_bytes().last()?.to_ascii_lowercase() {
        b'k' => (&value[..value.len() - 1], 1024),
        b'm' => (&value[..value.len() - 1], 1024 * 1024),
        b'g' => (&value[..value.len() - 1], 1024 * 1024 * 1024),
        _ => (value, 1024),
    };
    value.parse::<u64>().ok()?.checked_mul(units)
}

fn parse_processes(lines: &str, with_cpu: bool) -> Result<Vec<GuestProcess>> {
    let mut processes = Vec::new();
    for line in lines.lines() {
        let mut fields = line.split_whitespace();
        let Some(pid) = fields.next().and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        let Some(owner) = fields.next() else { continue };
        let cpu = if with_cpu {
            fields
                .next()
                .and_then(|n| n.replace(',', ".").parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value >= 0.)
        } else {
            None
        };
        let Some(memory) = fields.next().and_then(resident_bytes) else {
            continue;
        };
        let name = fields.collect::<Vec<_>>().join(" ");
        if !name.is_empty() {
            processes.push(GuestProcess {
                pid,
                owner: owner.to_owned(),
                cpu,
                memory,
                name,
            });
        }
    }
    ensure!(
        !processes.is_empty() || lines.trim().is_empty(),
        tr::environment_format()
    );
    processes.sort_unstable_by(|a, b| {
        b.cpu
            .unwrap_or(-1.)
            .total_cmp(&a.cpu.unwrap_or(-1.))
            .then(b.memory.cmp(&a.memory))
            .then(a.pid.cmp(&b.pid))
    });
    Ok(processes)
}

#[cfg(any(windows, test))]
fn listening_ports(lines: &str, netstat: bool) -> Vec<String> {
    let mut ports = Vec::new();
    for line in lines.lines() {
        let mut fields = line.split_whitespace();
        let protocol = match fields.next() {
            Some("tcp" | "tcp6") => "TCP",
            Some("udp" | "udp6") => "UDP",
            _ => continue,
        };
        // ss includes the socket state before Recv-Q and Send-Q.
        let Some(addr) = fields.nth(if netstat { 2 } else { 3 }) else {
            continue;
        };
        if !addr.contains(':') {
            continue;
        }
        let mut entry = format!("{protocol}  {addr}");
        if !netstat
            && let Some((_, rest)) = line.split_once("pid=")
            && let Some(pid) = rest.split(',').next().and_then(|v| v.parse::<u32>().ok())
        {
            entry.push_str(&format!("  ·  PID {pid}"));
        }
        ports.push(entry);
    }
    ports.sort_unstable();
    ports.dedup();
    ports
}

pub fn details(item: &Environment) -> Result<Details> {
    match item.backend {
        Backend::Docker => {
            validate(&item.id)?;
            let lines = probe::text(docker().args(["top", &item.id, "-eo", COLUMNS]), 8)?;
            Ok(Details {
                processes: parse_processes(&lines, true)?,
                listeners: None,
            })
        }
        #[cfg(windows)]
        Backend::Wsl => {
            // Recheck immediately before invocation. Never intentionally launch
            // a stopped distro, and never inject a name or query into a shell.
            let query = |args: &[&str]| -> Result<String> {
                ensure!(
                    !item.id.starts_with('-')
                        && running_distributions()?
                            .lines()
                            .any(|s| s.trim() == item.id),
                    tr::wsl_stopped()
                );
                probe::text(
                    wsl()
                        .args(["--distribution", &item.id, "--exec"])
                        .args(args),
                    6,
                )
            };
            let processes = query(&["ps", "-eo", COLUMNS])
                .and_then(|lines| parse_processes(&lines, true))
                .or_else(|_| {
                    let rows = query(&["ps", "-o", "pid,user,rss,comm"])?;
                    parse_processes(&rows, false)
                })?;
            let listeners = query(&["ss", "-H", "-lntup"])
                .map(|s| listening_ports(&s, false))
                .or_else(|_| query(&["netstat", "-lntu"]).map(|s| listening_ports(&s, true)))
                .ok();
            Ok(Details {
                processes,
                listeners,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn docker_identity_search_and_metrics_are_joined_by_id() {
        let id = "a".repeat(64);
        let rows = serde_json::json!([
            id,
            "db",
            "postgres:17",
            "running",
            "Up 3 hours",
            "127.0.0.1:5532->5432/tcp",
            "Team Alpha"
        ]);
        let mut data = parse_docker(&rows.to_string()).unwrap();
        assert!(data[0].matches("team alpha") && data[0].matches("5532"));
        merge_stats(
            &mut data,
            r#"{"ID":"aaaaaaaaaaaa","CPUPerc":"3.1%","MemUsage":"1.2GiB / 4GiB"}"#,
        );
        assert_eq!(data[0].cpu.as_deref(), Some("3.1%"));
        assert_eq!(data[0].memory.as_deref(), Some("1.2GiB"));
        assert!(validate("--all").is_err());
        assert!(validate("db").is_err());
    }
    #[test]
    fn guest_pids_and_names_remain_distinct_from_host_processes() {
        let rows = parse_processes(
            "PID USER %CPU RSS COMMAND\n12 alice 0,7 8192 My Worker\n3 root 1.0 15 init\n",
            true,
        )
        .unwrap();
        assert_eq!(rows[0].pid, 3);
        assert_eq!(rows[1].name, "My Worker");
        assert_eq!(rows[1].memory, 8388608);
        assert!(parse_processes("unexpected format", true).is_err());
    }
    #[test]
    fn minimal_guests_have_no_cpu_column_and_may_scale_rss() {
        let rows = parse_processes(
            "PID USER RSS COMMAND\n5 root 128m Worker\n2 root 64 init",
            false,
        )
        .unwrap();
        assert_eq!(rows[0].cpu, None);
        assert_eq!(rows[0].memory, 128 * 1024 * 1024);
        assert_eq!(rows[1].memory, 65536);
        assert_eq!(
            listening_ports(
                "Proto Recv-Q Send-Q Local Address Foreign Address State\n\
            tcp 0 0 127.0.0.1:8000 0.0.0.0:* LISTEN\nudp 0 0 :::90 :::*",
                true
            ),
            ["TCP  127.0.0.1:8000", "UDP  :::90"]
        );
        assert_eq!(
            listening_ports(
                "tcp LISTEN 0 8 [::1]:9090 [::]:* users:((\"test\",pid=123,fd=8))",
                false
            ),
            ["TCP  [::1]:9090  ·  PID 123"]
        );
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "requires TASKER_TEST_WSL_DISTRO naming an already running test distribution"]
    fn inspect_active_wsl_distribution() {
        let name = std::env::var("TASKER_TEST_WSL_DISTRO").unwrap();
        let list = list(Backend::Wsl).unwrap();
        let item = list
            .entries
            .iter()
            .find(|e| e.id == name && e.running())
            .unwrap();
        let snapshot = details(item).unwrap();
        assert!(!snapshot.processes.is_empty());
        assert!(snapshot.listeners.is_some());
    }
    #[cfg(windows)]
    #[test]
    fn wsl_keeps_stopped_machines_separate_without_entering_them() {
        let entries = distributions("Ubuntu 24.04\r\nDebian\r\n", "Debian\r\n");
        assert_eq!(entries.len(), 2);
        assert!(!entries[0].running());
        assert!(entries[1].running());
    }
}
