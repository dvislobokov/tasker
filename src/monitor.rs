use crate::data::*;
use crate::platform;
use anyhow::{Context, Result};
use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};
use sysinfo::{
    DiskRefreshKind, Disks, Networks, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System,
    UpdateKind, Users,
};

pub struct Monitor {
    system: System,
    gpu: crate::gpu::Sampler,
    users: Option<Users>,
    networks: Option<Networks>,
    disks: Option<Disks>,
    storage: crate::storage::Sampler,
    host: Host,
    last: Option<Instant>,
    slow_refresh: Instant,
    previous: HashMap<ProcessKey, (u64, u64, u64)>,
}

fn per_second(new: u64, old: u64, seconds: f64) -> f64 {
    if seconds < 0.1 {
        return 0.;
    }
    new.saturating_sub(old) as f64 / seconds
}

impl Monitor {
    pub fn new() -> Result<Self> {
        let mut system = System::new().context("Не удалось получить информацию о системе")?;
        system.refresh_cpu_all();
        let host = Host {
            name: System::host_name().unwrap_or_else(|_| "Компьютер".into()),
            os: System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.into()),
            cpu_name: system
                .cpus()
                .first()
                .map(|p| p.brand().trim().to_owned())
                .unwrap_or_default(),
            cores: system.cpus().len().max(1),
            ..Default::default()
        };
        Ok(Self {
            system,
            gpu: crate::gpu::Sampler::new(),
            host,
            users: Users::new_with_refreshed_list().ok(),
            disks: Disks::new_with_refreshed_list().ok(),
            storage: crate::storage::Sampler::new(),
            networks: Networks::new_with_refreshed_list().ok(),
            last: None,
            slow_refresh: Instant::now(),
            previous: HashMap::new(),
        })
    }

    pub fn sample(&mut self) -> Sample {
        let sys = &mut self.system;
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .with_user(UpdateKind::OnlyIfNotSet)
                .with_exe(UpdateKind::OnlyIfNotSet)
                .without_tasks(),
        );
        let facts = platform::process_facts();
        let now = Instant::now();
        let elapsed = self
            .last
            .replace(now)
            .map(|then| now.duration_since(then).as_secs_f64())
            .unwrap_or_default();
        let measured = elapsed >= 0.1;
        if self.slow_refresh.elapsed() >= Duration::from_secs(60) {
            if let Some(disks) = &mut self.disks {
                disks.refresh(true);
            }
            if let Some(users) = &mut self.users {
                users.refresh();
            }
            self.slow_refresh = now;
        } else if let Some(disks) = &mut self.disks {
            disks.refresh_specifics(
                false,
                DiskRefreshKind::nothing().with_storage().with_io_usage(),
            );
        }
        let host = &mut self.host;
        host.uptime = System::uptime().unwrap_or_default();
        host.total_memory = sys.total_memory();
        host.swap = sys.used_swap();
        host.storage = self.disks.as_ref().and_then(|ds| {
            let mount = if cfg!(windows) {
                std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\"
            } else {
                "/".into()
            };
            ds.iter()
                .find(|d| {
                    d.mount_point()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&mount)
                })
                .or_else(|| ds.first())
                .map(|d| {
                    (
                        d.mount_point().to_string_lossy().into_owned(),
                        d.total_space(),
                        d.available_space(),
                    )
                })
        });

        let mut sample = Sample {
            host: host.clone(),
            gpus: self.gpu.sample(),
            drives: self.storage.sample(self.disks.as_ref(), elapsed),
            measured,
            usage: Usage {
                cpu: if measured {
                    sys.global_cpu_usage().clamp(0., 100.)
                } else {
                    0.
                },
                memory: sys.used_memory(),
                ..Default::default()
            },
            ..Default::default()
        };
        sample.usage.gpu = sample.gpus.iter().filter_map(|g| g.busy).reduce(f32::max);
        if let Some(networks) = &mut self.networks {
            networks.refresh(true);
            for (name, data) in networks.iter() {
                let addresses = data.ip_networks();
                if !addresses.is_empty() && addresses.iter().all(|n| n.addr.is_loopback()) {
                    continue;
                }
                let addr = addresses
                    .iter()
                    .find(|n| n.addr.is_ipv4())
                    .or_else(|| addresses.first());
                sample.interfaces.push(Interface {
                    name: name.to_string_lossy().into_owned(),
                    address: addr.map(|n| n.addr.to_string()).unwrap_or_default(),
                    received: per_second(data.received(), 0, elapsed),
                    sent: per_second(data.transmitted(), 0, elapsed),
                    total_received: data.total_received(),
                    total_sent: data.total_transmitted(),
                });
            }
            sample.interfaces.sort_by(|a, b| {
                (b.received + b.sent)
                    .total_cmp(&(a.received + a.sent))
                    .then(a.name.cmp(&b.name))
            });
            let (rx, tx) = sample.traffic();
            sample.usage.network = Some(rx + tx);
        }

        let mut counts = HashMap::<u32, u32>::new();
        match sockets() {
            Ok(items) => {
                for row in &items {
                    if let Some(pid) = row.pid {
                        *counts.entry(pid).or_default() += 1;
                    }
                }
                sample.sockets = items;
            }
            Err(err) => sample.socket_error = Some(err.to_string()),
        }
        let mut counters = HashMap::with_capacity(sys.processes().len());
        sample.processes.reserve(sys.processes().len());
        for (pid, p) in sys.processes() {
            let pid = pid.as_u32();
            if pid == 0 {
                continue;
            }
            let native = facts.counters.get(&pid);
            if let Some(record) = native
                && p.start_time() != 0
                && record.creation / 10_000_000 != p.start_time().saturating_add(11_644_473_600)
            {
                // The two OS snapshots straddled a PID reuse. Never pair an old name with a new target.
                continue;
            }
            let key = ProcessKey {
                pid,
                started: native.map_or_else(|| p.start_time(), |record| record.creation),
            };
            let binary = p.name().to_string_lossy().into_owned();
            let exe = p.exe().map(|p| p.to_owned());
            let owner = p
                .user_id()
                .and_then(|id| self.users.as_ref()?.get_user_by_id(id))
                .map(|u| u.name().to_owned())
                .or_else(|| platform::owner(p))
                .unwrap_or_else(|| "—".into());
            let name = display_name(&binary);
            let kind = platform::kind(p, &owner, &facts);
            let disk = p.disk_usage();
            let totals = native.map_or((disk.total_read_bytes, disk.total_written_bytes, 0), |n| {
                (n.read, n.written, n.cpu_100ns)
            });
            let (rd, wr, cpu_ticks) = self
                .previous
                .get(&key)
                .map(|prev| {
                    (
                        per_second(totals.0, prev.0, elapsed),
                        per_second(totals.1, prev.1, elapsed),
                        per_second(totals.2, prev.2, elapsed),
                    )
                })
                .unwrap_or_default();
            counters.insert(key, totals);
            let disk = IoRates {
                read: rd,
                write: wr,
            };
            sample.usage.disk += disk;
            let usage = Usage {
                cpu: if measured {
                    let single_core = if native.is_some() {
                        (cpu_ticks / 100_000.) as f32
                    } else {
                        p.cpu_usage()
                    };
                    (single_core / host.cores as f32).clamp(0., 100.)
                } else {
                    0.
                },
                memory: native.map_or_else(|| p.memory(), |record| record.memory),
                gpu: sample
                    .gpus
                    .iter()
                    .filter_map(|g| g.process_busy(pid))
                    .reduce(f32::max),
                disk,
                network: None,
            };
            sample.processes.push(Process {
                key,
                parent: p.parent().map(|id| id.as_u32()),
                name,
                binary,
                exe,
                owner,
                kind,
                usage,
                threads: facts.threads.get(&pid).copied(),
                runtime: p.run_time(),
                sockets: counts.get(&pid).copied().unwrap_or_default(),
                paused: p.status() == ProcessStatus::Stop || facts.paused.contains(&key),
                protected: platform::protected(p),
            });
        }
        self.previous = counters;
        // Process I/O also counts pipes and other devices. Prefer hardware counters
        // and only use the process sum when the OS exposes no disk counters.
        if let Some(total) = sample
            .drives
            .iter()
            .filter_map(|d| d.rates)
            .reduce(|mut sum, io| {
                sum += io;
                sum
            })
        {
            sample.usage.disk = total;
            sample.device_io = true;
        }
        sample.processes.sort_unstable_by_key(|p| p.key);
        sample
    }
}

fn endpoint(addr: IpAddr, port: u16) -> String {
    SocketAddr::new(addr, port).to_string()
}

fn sockets() -> Result<Vec<Socket>> {
    let list = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )?;
    let mut result = Vec::with_capacity(list.len());
    for socket in list {
        let (protocol, local, remote, state) = match socket.protocol_socket_info {
            ProtocolSocketInfo::Tcp(s) => {
                let status = match s.state {
                    TcpState::Listen => "Ожидание".to_string(),
                    TcpState::Established => "Подключено".to_string(),
                    other => match format!("{other:?}").as_str() {
                        "TimeWait" => "Закрывается",
                        "FinWait1" | "FinWait2" | "Closing" => "Завершение",
                        "SynSent" | "SynReceived" => "Подключение",
                        "Closed" | "DeleteTcb" => "Закрыто",
                        "CloseWait" | "LastAck" => "Ожидание",
                        "Unknown" => "Неизвестно",
                        other => other,
                    }
                    .to_owned(),
                };
                (
                    "TCP",
                    endpoint(s.local_addr, s.local_port),
                    (s.remote_port != 0).then(|| endpoint(s.remote_addr, s.remote_port)),
                    status,
                )
            }
            ProtocolSocketInfo::Udp(s) => (
                "UDP",
                endpoint(s.local_addr, s.local_port),
                None,
                "Открыт".into(),
            ),
        };
        let mut pids = socket.associated_pids;
        if pids.is_empty() {
            pids.push(0);
        }
        for pid in pids {
            result.push(Socket {
                pid: (pid != 0).then_some(pid),
                protocol,
                local: local.clone(),
                remote: remote.clone(),
                state: state.clone(),
            });
        }
    }
    result.sort_unstable_by(|a, b| {
        b.pid
            .is_some()
            .cmp(&a.pid.is_some())
            .then((b.state == "Подключено").cmp(&(a.state == "Подключено")))
            .then(b.remote.is_some().cmp(&a.remote.is_some()))
            .then(a.pid.cmp(&b.pid))
            .then(a.local.cmp(&b.local))
            .then(a.remote.cmp(&b.remote))
    });
    Ok(result)
}

/// Docker Desktop starts a GUI, a backend, and several packaged helpers.
/// Keep the process identity available separately from the family caption.
pub fn docker_component(binary: &str) -> bool {
    let lower = binary.to_ascii_lowercase();
    docker_name(lower.strip_suffix(".exe").unwrap_or(&lower))
}

fn docker_name(name: &str) -> bool {
    name.starts_with("com.docker.")
        || matches!(
            name,
            "docker desktop"
                | "docker desktop backend"
                | "docker"
                | "dockerd"
                | "docker-compose"
                | "docker-credential-desktop"
                | "docker-sandbox"
                | "docker-buildx"
        )
}

pub fn app_identity(binary: &str) -> Option<(&'static str, &'static str)> {
    let lower = binary.to_lowercase();
    Some(match lower.strip_suffix(".exe").unwrap_or(&lower) {
        "chrome" | "google chrome" | "google-chrome" | "google-chrome-stable" => {
            ("Google Chrome", "chrome")
        }
        "code" | "visual studio code" | "code - insiders" => ("Visual Studio Code", "code"),
        name if docker_name(name) => ("Docker Desktop", "docker"),
        "msedge" | "microsoft edge" => ("Microsoft Edge", "edge"),
        "telegram" | "telegram-desktop" | "telegram desktop" => ("Telegram Desktop", "telegram"),
        "spotify" => ("Spotify", "spotify"),
        "figma" => ("Figma", "figma"),
        "slack" => ("Slack", "slack"),
        "discord" => ("Discord", "discord"),
        "firefox" => ("Firefox", "firefox"),
        "node" | "nodejs" => ("node", "node"),
        "rust-analyzer" => ("rust-analyzer", "rust"),
        "rustc" => ("rustc", "rust"),
        "idea64" | "idea" => ("IntelliJ IDEA", "idea"),
        "python" | "python3" | "pythonw" => ("Python", "python"),
        "zoom" | "zoom.us" => ("Zoom", "zoom"),
        "git" => ("Git", "git"),
        "githubdesktop" => ("GitHub Desktop", "github"),
        "postgres" => ("postgres", "postgres"),
        "nginx" => ("nginx", "nginx"),
        "redis-server" => ("Redis", "redis"),
        "tasker" => ("Tasker", "tasker"),
        "go" => ("go", "go"),
        _ => return None,
    })
}

pub fn display_name(binary: &str) -> String {
    if let Some((name, icon)) = app_identity(binary) {
        if icon == "docker" {
            let component = binary.strip_suffix(".exe").unwrap_or(binary);
            if !component.eq_ignore_ascii_case("Docker Desktop") {
                return component.to_owned();
            }
        }
        return name.into();
    }
    match binary.to_ascii_lowercase().as_str() {
        "explorer.exe" => "Проводник Windows".into(),
        "taskmgr.exe" => "Диспетчер задач".into(),
        "dwm.exe" => "Диспетчер окон рабочего стола".into(),
        "notepad.exe" => "Блокнот".into(),
        "windowsterminal.exe" => "Windows Terminal".into(),
        "powershell.exe" => "Windows PowerShell".into(),
        _ => binary.strip_suffix(".exe").unwrap_or(binary).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rates_use_real_elapsed_time_and_never_wrap() {
        assert_eq!(per_second(500, 100, 2.), 200.);
        assert_eq!(per_second(1, 800, 2.), 0.);
        assert_eq!(per_second(500, 0, 0.), 0.);
    }
    #[test]
    fn names_and_ipv6_are_unambiguous() {
        assert_eq!(display_name("Chrome.EXE"), "Google Chrome");
        assert_eq!(display_name("проект.exe"), "проект");
        assert_eq!(endpoint("::1".parse().unwrap(), 8080), "[::1]:8080");
    }
}
