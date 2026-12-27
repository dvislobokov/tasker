use crate::data::{Drive, DriveHealth, IoRates};
use crate::i18n::text as tr;
use crate::platform::pdh::{Counter, Query};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use wmi::WMIConnection;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Metadata {
    number: u32,
    friendly_name: Option<String>,
    health_status: Option<u16>,
    bus_type: Option<u16>,
    is_offline: Option<bool>,
}

impl Metadata {
    fn health(&self) -> Option<DriveHealth> {
        if self.is_offline == Some(true) {
            return Some(DriveHealth::Offline);
        }
        match self.health_status? {
            0 => Some(DriveHealth::Healthy),
            1 => Some(DriveHealth::Warning),
            2 => Some(DriveHealth::Failed),
            _ => None,
        }
    }

    fn bus(&self) -> &'static str {
        match self.bus_type {
            Some(3) => "ATA",
            Some(7) => "USB",
            Some(10) => "SAS",
            Some(11) => "SATA",
            Some(17) => "NVMe",
            _ => "",
        }
    }
}

fn request_metadata() -> Receiver<Vec<Metadata>> {
    // A cold storage provider can take seconds. Never delay the first process list.
    let (sender, receiver) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("tasker-storage".into())
        .spawn(move || {
            let items = WMIConnection::with_namespace_path(r"ROOT\Microsoft\Windows\Storage")
                .and_then(|connection| {
                    connection.raw_query(
                "SELECT Number, FriendlyName, HealthStatus, BusType, IsOffline FROM MSFT_Disk"
            )
                })
                .unwrap_or_default();
            let _ = sender.send(items);
        });
    receiver
}

struct Counters {
    query: Query,
    read: Counter,
    write: Counter,
    idle: Counter,
    iops: Counter,
    latency: Counter,
}

impl Counters {
    fn open() -> Option<Self> {
        let query = Query::open()?;
        let read = query.add(r"\PhysicalDisk(*)\Disk Read Bytes/sec");
        let write = query.add(r"\PhysicalDisk(*)\Disk Write Bytes/sec");
        let idle = query.add(r"\PhysicalDisk(*)\% Idle Time");
        let iops = query.add(r"\PhysicalDisk(*)\Disk Transfers/sec");
        let latency = query.add(r"\PhysicalDisk(*)\Avg. Disk sec/Transfer");
        if !read.available() || !write.available() {
            return None;
        }
        // Rate counters require two timestamps.
        query.collect();
        Some(Self {
            query,
            read,
            write,
            idle,
            iops,
            latency,
        })
    }
}

#[derive(Default)]
struct Activity {
    mounts: Vec<String>,
    read: Option<f64>,
    write: Option<f64>,
    idle: Option<f64>,
    iops: Option<f64>,
    latency: Option<f64>,
}

impl Activity {
    fn drive(self, number: u32, volumes: &[Drive], metadata: &[Metadata]) -> Drive {
        let mut drive = Drive {
            id: u64::from(number),
            label: tr::disk_number(number),
            rates: self
                .read
                .zip(self.write)
                .map(|(read, write)| IoRates { read, write }),
            busy: self.idle.map(|idle| (100. - idle).clamp(0., 100.)),
            iops: self.iops,
            latency_ms: self
                .latency
                .filter(|_| self.iops.is_none_or(|v| v > 0.))
                .map(|s| s * 1000.),
            ..Default::default()
        };
        if !self.mounts.is_empty() {
            drive.label.push_str(" · ");
            drive.label.push_str(&self.mounts.join(" "));
        }
        for volume in volumes {
            if self
                .mounts
                .iter()
                .any(|letter| volume.label.eq_ignore_ascii_case(letter))
            {
                drive.capacity = drive.capacity.saturating_add(volume.capacity);
                drive.free = drive.free.saturating_add(volume.free);
                if drive.kind.is_empty() {
                    drive.kind = volume.kind.clone();
                }
            }
        }
        if let Some(device) = metadata.iter().find(|m| m.number == number) {
            drive.model = device.friendly_name.clone().unwrap_or_default();
            drive.health = device.health();
            drive.kind = [drive.kind.as_str(), device.bus()]
                .into_iter()
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
        }
        drive
    }
}

fn instance<'a>(all: &'a mut BTreeMap<u32, Activity>, name: &str) -> Option<&'a mut Activity> {
    let mut parts = name.split_whitespace();
    // Excludes _Total. A single physical drive may contain more than one mounted volume.
    let index = parts.next()?.parse::<u32>().ok()?;
    Some(all.entry(index).or_insert_with(|| Activity {
        mounts: parts.map(str::to_ascii_uppercase).collect(),
        ..Default::default()
    }))
}

pub(super) struct Sampler {
    counters: Option<Counters>,
    metadata: Vec<Metadata>,
    pending: Option<Receiver<Vec<Metadata>>>,
    last_request: Instant,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            counters: Counters::open(),
            metadata: Vec::new(),
            pending: Some(request_metadata()),
            last_request: Instant::now(),
        }
    }

    pub fn sample(&mut self, volumes: &[Drive]) -> Option<Vec<Drive>> {
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(items) => {
                    self.metadata = items;
                    self.pending = None;
                }
                Err(TryRecvError::Disconnected) => self.pending = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.pending.is_none() && self.last_request.elapsed() >= Duration::from_secs(60) {
            self.last_request = Instant::now();
            self.pending = Some(request_metadata());
            if self.counters.is_none() {
                self.counters = Counters::open();
            }
        }
        let counters = self.counters.as_mut()?;
        if !counters.query.collect() {
            return None;
        }
        let mut all = BTreeMap::new();
        for (counter, field) in [
            (counters.read, 0),
            (counters.write, 1),
            (counters.idle, 2),
            (counters.iops, 3),
            (counters.latency, 4),
        ] {
            counters.query.values(counter, |name, value| {
                let Some(disk) = instance(&mut all, name) else {
                    return;
                };
                match field {
                    0 => disk.read = Some(value),
                    1 => disk.write = Some(value),
                    2 => disk.idle = Some(value),
                    3 => disk.iops = Some(value),
                    _ => disk.latency = Some(value),
                }
            });
        }
        if all.is_empty() {
            return None;
        }
        Some(
            all.into_iter()
                .map(|(id, io)| io.drive(id, volumes, &self.metadata))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_device_with_two_volumes_and_a_total_is_counted_once() {
        let mut all = BTreeMap::new();
        assert!(instance(&mut all, "_Total").is_none());
        instance(&mut all, "0 d: e:").unwrap().read = Some(120.);
        instance(&mut all, "0 d: e:").unwrap().write = Some(20.);
        let volumes = ["D:", "E:", "C:"].map(|s| Drive {
            label: s.into(),
            capacity: 100,
            free: 25,
            kind: "SSD".into(),
            ..Default::default()
        });
        let metadata = [Metadata {
            number: 0,
            health_status: Some(0),
            bus_type: Some(11),
            ..Default::default()
        }];
        let drive = all.remove(&0).unwrap().drive(0, &volumes, &metadata);
        assert!(all.is_empty());
        assert_eq!(drive.rates.unwrap().total(), 140.);
        assert_eq!(drive.capacity, 200);
        assert_eq!(drive.free, 50);
        assert_eq!(drive.kind, "SSD · SATA");
        assert_eq!(drive.health, Some(DriveHealth::Healthy));
        assert_eq!(Metadata::default().health(), None);
        assert_eq!(
            Metadata {
                health_status: Some(5),
                ..Default::default()
            }
            .health(),
            None
        );
    }
}
