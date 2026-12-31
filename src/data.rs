use crate::i18n::text as tr;
use chrono::{DateTime, Local};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A PID alone can belong to a different process by the time the user confirms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProcessKey {
    pub pid: u32,
    /// Opaque creation identifier. Windows uses the full FILETIME when available.
    pub started: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    App,
    Background,
    System,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::App => tr::applications(),
            Self::Background => tr::background(),
            Self::System => tr::system_processes(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Metric {
    #[default]
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
}

impl Metric {
    pub const ALL: [Metric; 5] = [
        Self::Cpu,
        Self::Memory,
        Self::Disk,
        Self::Network,
        Self::Gpu,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => tr::processor(),
            Self::Memory => tr::memory(),
            Self::Disk => tr::disk(),
            Self::Network => tr::network(),
            Self::Gpu => "GPU",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::Cpu | Self::Gpu => "%",
            Self::Memory => tr::gigabytes(),
            Self::Disk => tr::mb_per_sec(),
            Self::Network => tr::megabits_per_sec(),
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct IoRates {
    pub read: f64,
    pub write: f64,
}

impl IoRates {
    pub fn total(self) -> f64 {
        self.read + self.write
    }
}

impl std::ops::AddAssign for IoRates {
    fn add_assign(&mut self, other: Self) {
        self.read += other.read;
        self.write += other.write;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveHealth {
    Healthy,
    Warning,
    Failed,
    Offline,
}

impl DriveHealth {
    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => tr::healthy(),
            Self::Warning => tr::needs_attention(),
            Self::Failed => tr::failed(),
            Self::Offline => tr::offline(),
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Drive {
    pub id: u64,
    pub label: String,
    pub model: String,
    pub kind: String,
    pub health: Option<DriveHealth>,
    /// Capacity and free bytes of mounted volumes, separate from raw device size.
    pub capacity: u64,
    pub free: u64,
    pub rates: Option<IoRates>,
    pub busy: Option<f64>,
    pub iops: Option<f64>,
    pub latency_ms: Option<f64>,
}

/// All rates are bytes/s. CPU is normalized across logical processors.
#[derive(Clone, Copy, Debug, Default)]
pub struct Usage {
    pub cpu: f32,
    /// Busiest engine across the available adapters, in percent.
    pub gpu: Option<f32>,
    pub memory: u64,
    pub disk: IoRates,
    pub network: Option<f64>,
}

impl Usage {
    pub fn value(self, metric: Metric) -> Option<f64> {
        match metric {
            Metric::Cpu => Some(self.cpu as f64),
            Metric::Gpu => self.gpu.map(f64::from),
            Metric::Memory => Some(gib(self.memory)),
            Metric::Disk => Some(self.disk.total() / 1_048_576.0),
            Metric::Network => self.network.map(mbps),
        }
    }
}

/// Device identifier and physical node. Stable across changes in enumeration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GpuId(pub u64, pub u32);

#[derive(Clone, Debug, Default)]
pub struct Gpu {
    pub id: GpuId,
    pub name: String,
    pub busy: Option<f32>,
    pub dedicated: Option<u64>,
    pub capacity: Option<u64>,
    pub shared: Option<u64>,
    /// One entry per hardware engine, even when two engines share a type.
    pub engines: Vec<(String, f32)>,
    /// PID -> (engine index, percentage). An empty list means a measured idle PID.
    pub processes: HashMap<u32, Vec<(u32, f32)>>,
}

impl Gpu {
    pub fn process_busy(&self, pid: u32) -> Option<f32> {
        self.processes
            .get(&pid)
            .map(|loads| loads.iter().map(|(_, value)| *value).fold(0., f32::max))
    }
}

#[derive(Clone, Debug)]
pub struct Process {
    pub key: ProcessKey,
    pub parent: Option<u32>,
    pub name: String,
    pub binary: String,
    pub exe: Option<PathBuf>,
    pub owner: String,
    pub kind: Kind,
    pub usage: Usage,
    pub threads: Option<usize>,
    pub runtime: u64,
    pub sockets: u32,
    pub paused: bool,
    pub protected: bool,
}

impl Process {
    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.key.pid.to_string().contains(query)
            || [&self.name, &self.binary, &self.owner]
                .iter()
                .any(|v| v.to_lowercase().contains(query))
    }

    pub fn pin_id(&self) -> String {
        self.exe
            .as_ref()
            .and_then(|path| path.to_str())
            .unwrap_or(&self.binary)
            .to_string()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Host {
    pub name: String,
    pub os: String,
    pub cpu_name: String,
    pub cores: usize,
    pub uptime: u64,
    pub total_memory: u64,
    pub swap: u64,
    pub storage: Option<(String, u64, u64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Interface {
    pub name: String,
    pub address: String,
    pub received: f64,
    pub sent: f64,
    pub total_received: u64,
    pub total_sent: u64,
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub pid: Option<u32>,
    pub protocol: &'static str,
    pub local: String,
    pub remote: Option<String>,
    pub connected: bool,
    pub state: String,
}

/// Measured byte rates for traffic attributed by the OS, not socket counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transfer {
    pub received: f64,
    pub sent: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub host: Host,
    pub gpus: Vec<Gpu>,
    pub drives: Vec<Drive>,
    pub processes: Vec<Process>,
    pub usage: Usage,
    pub device_io: bool,
    pub interfaces: Vec<Interface>,
    pub sockets: Vec<Socket>,
    pub socket_error: Option<String>,
    pub transfers: HashMap<ProcessKey, Transfer>,
    pub transfer_warning: Option<&'static str>,
    pub measured: bool,
}

impl Sample {
    pub fn process(&self, key: ProcessKey) -> Option<&Process> {
        self.by_pid(key.pid).filter(|p| p.key == key)
    }

    pub fn by_pid(&self, pid: u32) -> Option<&Process> {
        // Monitor keeps the snapshot in PID order. This lookup runs for every
        // visible socket and every process in a network sample.
        self.processes
            .binary_search_by_key(&pid, |p| p.key.pid)
            .ok()
            .map(|index| &self.processes[index])
    }

    pub fn traffic(&self) -> (f64, f64) {
        self.interfaces
            .iter()
            .fold((0., 0.), |(rx, tx), n| (rx + n.received, tx + n.sent))
    }
}

/// The graph retains numbers only. It never keeps old process names or paths.
struct Point {
    instant: Instant,
    total: Usage,
    items: Box<[(ProcessKey, Usage)]>,
    gpus: Vec<GpuPoint>,
    drives: Vec<(u64, IoRates)>,
}

fn reading<T: Copy>(rows: &[(ProcessKey, T)], key: ProcessKey) -> Option<T> {
    rows.binary_search_by_key(&key, |(id, _)| *id)
        .ok()
        .map(|i| rows[i].1)
}

struct GpuPoint {
    id: GpuId,
    busy: f32,
    processes: Box<[(ProcessKey, f32)]>,
}

#[derive(Default)]
pub struct History(VecDeque<Point>);

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub ago: f64,
    pub primary: f64,
    pub secondary: Option<f64>,
}

fn pack_readings<T>(rows: impl Iterator<Item = (ProcessKey, T)>) -> Box<[(ProcessKey, T)]> {
    let mut items: Box<[_]> = rows.collect();
    if !items.is_sorted_by_key(|(id, _)| *id) {
        items.sort_unstable_by_key(|(id, _)| *id);
    }
    items
}

impl History {
    pub fn push(&mut self, now: Instant, snapshot: &Sample) {
        if !snapshot.measured {
            return;
        }
        let retention = Duration::from_secs(900);
        while self
            .0
            .front()
            .is_some_and(|p| now.duration_since(p.instant) > retention)
        {
            self.0.pop_front();
        }
        // An immediate refresh after a command should replace this second's sample.
        if self
            .0
            .back()
            .is_some_and(|p| now.duration_since(p.instant) < Duration::from_millis(750))
        {
            self.0.pop_back();
        }
        // A sorted slice needs exactly one slot per process. Keeping a hash
        // table with spare capacity at every tick was costly over 15 minutes.
        let items = pack_readings(snapshot.processes.iter().map(|p| (p.key, p.usage)));
        self.0.push_back(Point {
            instant: now,
            total: snapshot.usage,
            drives: snapshot
                .drives
                .iter()
                .filter_map(|d| Some((d.id, d.rates?)))
                .collect(),
            gpus: snapshot
                .gpus
                .iter()
                .filter_map(|gpu| {
                    Some(GpuPoint {
                        id: gpu.id,
                        busy: gpu.busy?,
                        processes: pack_readings(snapshot.processes.iter().filter_map(|p| {
                            gpu.process_busy(p.key.pid).map(|value| (p.key, value))
                        })),
                    })
                })
                .collect(),
            items,
        });
    }

    pub fn readings(&self, metric: Metric, period: u64, key: Option<ProcessKey>) -> Vec<Reading> {
        self.series(period, |p| {
            Some((
                p.total.value(metric)?,
                key.and_then(|id| reading(&p.items, id))
                    .and_then(|v| v.value(metric)),
            ))
        })
    }

    pub fn gpu_readings(&self, gpu: GpuId, period: u64, key: Option<ProcessKey>) -> Vec<Reading> {
        self.series(period, |p| {
            let sample = p.gpus.iter().find(|item| item.id == gpu)?;
            Some((
                sample.busy as f64,
                key.and_then(|id| reading(&sample.processes, id))
                    .map(f64::from),
            ))
        })
    }

    /// Both curves always refer to the same source. PID counters cover all devices.
    pub fn disk_readings(
        &self,
        drive: Option<u64>,
        period: u64,
        key: Option<ProcessKey>,
    ) -> Vec<Reading> {
        self.series(period, |p| {
            let io = if let Some(key) = key {
                reading(&p.items, key)?.disk
            } else if let Some(id) = drive {
                p.drives.iter().find(|(device, _)| *device == id)?.1
            } else {
                p.total.disk
            };
            Some((io.read / 1_048_576., Some(io.write / 1_048_576.)))
        })
    }

    fn series(
        &self,
        period: u64,
        values: impl Fn(&Point) -> Option<(f64, Option<f64>)>,
    ) -> Vec<Reading> {
        let Some(now) = self.0.back().map(|p| p.instant) else {
            return Vec::new();
        };
        let start = self
            .0
            .partition_point(|p| now.duration_since(p.instant).as_secs_f64() > period as f64 + 0.1);
        self.0
            .range(start..)
            .filter_map(|p| {
                let ago = now.duration_since(p.instant).as_secs_f64();
                let (primary, secondary) = values(p)?;
                Some(Reading {
                    ago: ago.min(period as f64),
                    primary,
                    secondary,
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    Running,
    Stopped,
    Failed,
    Paused,
    Pending,
}

impl ServiceState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => tr::running(),
            Self::Stopped => tr::stopped(),
            Self::Failed => tr::error(),
            Self::Paused => tr::paused(),
            Self::Pending => tr::transitioning(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Service {
    pub name: String,
    pub title: String,
    pub description: String,
    pub state: ServiceState,
    pub pid: Option<u32>,
    pub automatic: Option<bool>,
    pub protected: bool,
}

impl Service {
    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || [&self.name, &self.title, &self.description]
                .iter()
                .any(|s| s.to_lowercase().contains(query))
            || self.pid.is_some_and(|pid| pid.to_string().contains(query))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => tr::details(),
            Self::Warn => tr::warning(),
            Self::Error => tr::error(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Event {
    pub millis: i64,
    pub source: String,
    pub message: String,
    pub level: Level,
    pub pid: Option<u32>,
}

impl Event {
    pub fn time(&self, date: bool) -> String {
        DateTime::from_timestamp_millis(self.millis)
            .map(|d| {
                d.with_timezone(&Local)
                    .format(if date {
                        "%Y-%m-%d %H:%M:%S"
                    } else {
                        "%H:%M:%S"
                    })
                    .to_string()
            })
            .unwrap_or_else(|| "—".into())
    }

    pub fn matches(&self, query: &str, level: Option<Level>) -> bool {
        level.is_none_or(|filter| self.level == filter)
            && (query.is_empty()
                || self.source.to_lowercase().contains(query)
                || self.message.to_lowercase().contains(query)
                || self.pid.is_some_and(|pid| pid.to_string().contains(query)))
    }
}

#[derive(Default)]
pub struct StartupInventory {
    pub entries: Vec<Startup>,
    pub unavailable: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startup {
    pub name: String,
    pub source: String,
    pub key: String,
    pub command: String,
    pub enabled: bool,
    pub editable: bool,
    #[cfg(windows)]
    pub(crate) target: crate::platform::StartupTarget,
    #[cfg(windows)]
    pub icon_path: Option<PathBuf>,
    #[cfg(windows)]
    pub missing_file: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessAction {
    Suspend,
    Resume,
    Terminate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAction {
    Start,
    Stop,
    Restart,
    Automatic(bool),
}

pub fn decimal(n: f64, digits: usize) -> String {
    let value = format!("{n:.digits$}");
    if crate::i18n::current().uses_decimal_comma() {
        value.replace('.', ",")
    } else {
        value
    }
}

pub fn gib(bytes: u64) -> f64 {
    bytes as f64 / 1_073_741_824.0
}
pub fn mbps(rate: f64) -> f64 {
    rate * 8.0 / 1_000_000.0
}
pub fn memory(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        tr::memory_gb(decimal(gib(bytes), 2))
    } else if bytes >= 1 << 20 || bytes == 0 {
        tr::memory_mb(bytes.div_ceil(1 << 20))
    } else {
        tr::memory_kb(bytes.div_ceil(1024))
    }
}
pub fn speed(n: f64, unit: &str) -> String {
    if n > 0.0 && n < 0.05 {
        format!("<{} {unit}", decimal(0.1, 1))
    } else {
        format!("{} {unit}", decimal(n, 1))
    }
}
pub fn io_unit(rate: f64) -> (f64, &'static str) {
    if rate < 1024. {
        (1., tr::bytes_per_sec())
    } else if rate < 1_048_576. {
        (1024., tr::kb_per_sec())
    } else if rate < 1_073_741_824. {
        (1_048_576., tr::mb_per_sec())
    } else {
        (1_073_741_824., tr::gb_per_sec())
    }
}
pub fn io_reading(rate: f64) -> (String, &'static str) {
    let (divisor, unit) = io_unit(rate);
    let value = if divisor == 1. {
        (if rate > 0. { rate.round().max(1.) } else { 0. }).to_string()
    } else {
        decimal(rate / divisor, 1)
    };
    (value, unit)
}
pub fn io_speed(rate: f64) -> String {
    let (value, unit) = io_reading(rate);
    format!("{value} {unit}")
}
pub fn duration(seconds: u64) -> String {
    let days = seconds / 86400;
    let hms = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    );
    if days == 0 {
        hms
    } else {
        tr::duration_days(days, hms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_units_and_uptime() {
        use crate::i18n::Language::*;
        let (size, uptime, tiny, zero, kb, mb) = match crate::i18n::current() {
            En => (
                "1.50 GB",
                "1d 01:01:01",
                "<0.1 MB/s",
                "0 B/s",
                "1.5 KB/s",
                "1.0 MB/s",
            ),
            Ru => (
                "1,50 ГБ",
                "1 д 01:01:01",
                "<0,1 МБ/с",
                "0 Б/с",
                "1,5 КБ/с",
                "1,0 МБ/с",
            ),
            Es => (
                "1,50 GB",
                "1 d 01:01:01",
                "<0,1 MB/s",
                "0 B/s",
                "1,5 KB/s",
                "1,0 MB/s",
            ),
            It => (
                "1,50 GB",
                "1 g 01:01:01",
                "<0,1 MB/s",
                "0 B/s",
                "1,5 KB/s",
                "1,0 MB/s",
            ),
            Ja => (
                "1.50 GB",
                "1 日 01:01:01",
                "<0.1 MB/秒",
                "0 B/秒",
                "1.5 KB/秒",
                "1.0 MB/秒",
            ),
        };
        assert_eq!(memory(1536 << 20), size);
        assert_eq!(mbps(125_000.), 1.);
        assert_eq!(duration(90061), uptime);
        assert_eq!(speed(0.001, tr::mb_per_sec()), tiny);
        assert_eq!(Usage::default().value(Metric::Network), None);
        assert_eq!(Usage::default().value(Metric::Gpu), None);
        assert_eq!(io_speed(0.), zero);
        assert_eq!(io_speed(32.), format!("32 {}", tr::bytes_per_sec()));
        assert_eq!(io_speed(1536.), kb);
        assert_eq!(io_speed(1_048_576.), mb);
    }

    #[test]
    fn sensor_history_follows_device_ids_and_process_start_times() {
        let mut history = History::default();
        let start = Instant::now();
        let io = |r: u32, w: u32| IoRates {
            read: f64::from(r) * 1_048_576.,
            write: f64::from(w) * 1_048_576.,
        };
        let key = ProcessKey {
            pid: 73,
            started: 1000,
        };
        let mut sample = Sample {
            measured: true,
            usage: Usage {
                disk: io(21, 33),
                ..Default::default()
            },
            drives: vec![
                Drive {
                    id: 8,
                    rates: Some(io(3, 10)),
                    ..Default::default()
                },
                Drive {
                    id: 7,
                    rates: Some(io(18, 23)),
                    ..Default::default()
                },
            ],
            gpus: vec![
                Gpu {
                    id: GpuId(17, 0),
                    busy: Some(12.),
                    processes: HashMap::from([(key.pid, vec![(3, 8.)])]),
                    ..Default::default()
                },
                Gpu {
                    id: GpuId(28, 1),
                    busy: Some(30.),
                    ..Default::default()
                },
            ],
            processes: vec![Process {
                key,
                parent: None,
                name: String::new(),
                binary: String::new(),
                exe: None,
                owner: String::new(),
                kind: Kind::App,
                usage: Usage {
                    disk: io(4, 5),
                    ..Default::default()
                },
                threads: None,
                runtime: 0,
                sockets: 0,
                paused: false,
                protected: false,
            }],
            ..Default::default()
        };
        history.push(start, &sample);
        sample.drives.reverse();
        sample.gpus.reverse();
        sample.processes[0].key.started += 1;
        history.push(start + Duration::from_secs(2), &sample);
        let gpu = history.gpu_readings(GpuId(17, 0), 60, Some(key));
        assert_eq!(gpu[0].secondary, Some(8.));
        assert_eq!(gpu[1].secondary, None);
        assert_eq!(gpu[1].primary, 12.);
        let drive = history.disk_readings(Some(8), 60, None);
        assert_eq!(drive[1].primary, 3.);
        assert_eq!(drive[1].secondary, Some(10.));
        assert_eq!(
            history.disk_readings(None, 60, None)[0].secondary,
            Some(33.)
        );
        let by_process = history.disk_readings(None, 60, Some(key));
        assert_eq!(by_process.len(), 1);
        assert_eq!(by_process[0].primary, 4.);
        assert_eq!(by_process[0].secondary, Some(5.));
        assert!(history.disk_readings(Some(77), 60, None).is_empty());
    }
    #[test]
    #[ignore = "manual release-mode profile of the process samples kept in memory"]
    fn profile_history_storage() {
        use std::{hint::black_box, mem::size_of};
        const TICKS: usize = 450;
        type Entry = (ProcessKey, Usage);
        let rows: Vec<Entry> = (1..=300)
            .map(|pid| {
                (
                    ProcessKey {
                        pid,
                        started: 10_000 + u64::from(pid),
                    },
                    Usage {
                        cpu: pid as f32 * 0.1,
                        memory: u64::from(pid) << 20,
                        ..Usage::default()
                    },
                )
            })
            .collect();
        let map = || black_box(&rows).iter().copied().collect::<HashMap<_, _>>();
        let packed = || pack_readings(black_box(&rows).iter().copied());
        fn time<T>(build: impl Fn() -> T) -> Duration {
            let start = Instant::now();
            let entries: Vec<T> = (0..TICKS).map(|_| build()).collect();
            black_box(&entries);
            start.elapsed()
        }
        let (mut original, mut new) = (Vec::new(), Vec::new());
        for i in 0..7 {
            if i % 2 == 0 {
                original.push(time(map));
                new.push(time(packed));
            } else {
                new.push(time(packed));
                original.push(time(map));
            }
        }
        original.sort_unstable();
        new.sort_unstable();
        // HashMap::capacity is a lower bound. Excludes allocator overhead,
        // table metadata, GPU/drive history, UI and unrelated process memory.
        println!(
            "process history only, {} PIDs x {TICKS}, map >= {} B / {:?}, packed {} B / {:?}",
            rows.len(),
            size_of::<Entry>() * map().capacity() * TICKS,
            original[3],
            size_of_val(packed().as_ref()) * TICKS,
            new[3]
        );
    }

    #[test]
    fn history_expires_old_samples_and_does_not_invent_missing_pids() {
        let mut h = History::default();
        let start = Instant::now();
        let s = Sample {
            measured: true,
            ..Sample::default()
        };
        for t in (0..=1000).step_by(2) {
            h.push(start + Duration::from_secs(t), &s);
        }
        let r = h.readings(
            Metric::Cpu,
            60,
            Some(ProcessKey {
                pid: 99,
                started: 1,
            }),
        );
        assert_eq!(r.len(), 31);
        assert!(r.iter().all(|v| v.secondary.is_none()));
        assert_eq!(h.readings(Metric::Cpu, 900, None).len(), 451);
    }
}
