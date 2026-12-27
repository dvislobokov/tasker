//! Mounted volumes supply usable capacity. Hardware activity can span several volumes.
use crate::data::{Drive, IoRates};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use sysinfo::{DiskKind, Disks};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

pub(crate) struct Sampler {
    previous: HashMap<u64, (u64, u64)>,
    #[cfg(windows)]
    physical: windows::Sampler,
    #[cfg(target_os = "linux")]
    physical: linux::Sampler,
}

fn id_for(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn rates(now: (u64, u64), previous: (u64, u64), seconds: f64) -> Option<IoRates> {
    if seconds < 0.1 || now == (0, 0) {
        return None;
    }
    Some(IoRates {
        read: now.0.checked_sub(previous.0)? as f64 / seconds,
        write: now.1.checked_sub(previous.1)? as f64 / seconds,
    })
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            previous: HashMap::new(),
            #[cfg(windows)]
            physical: windows::Sampler::new(),
            #[cfg(target_os = "linux")]
            physical: linux::Sampler::default(),
        }
    }

    pub fn sample(&mut self, disks: Option<&Disks>, elapsed: f64) -> Vec<Drive> {
        let mut volumes = Vec::new();
        let mut counters = HashMap::new();
        if let Some(disks) = disks {
            for disk in disks.iter() {
                let mount = disk.mount_point();
                let id = id_for((mount, disk.name()));
                let usage = disk.usage();
                let totals = (usage.total_read_bytes, usage.total_written_bytes);
                let io = self
                    .previous
                    .get(&id)
                    .and_then(|old| rates(totals, *old, elapsed));
                counters.insert(id, totals);
                let kind = match disk.kind() {
                    DiskKind::SSD => "SSD",
                    DiskKind::HDD => "HDD",
                    _ => "",
                };
                volumes.push(Drive {
                    id,
                    label: mount.to_string_lossy().trim_end_matches('\\').to_owned(),
                    kind: kind.to_owned(),
                    capacity: disk.total_space(),
                    free: disk.available_space(),
                    rates: io,
                    ..Default::default()
                });
            }
        }
        self.previous = counters;
        #[cfg(windows)]
        if let Some(devices) = self.physical.sample(&volumes) {
            return devices;
        }
        #[cfg(target_os = "linux")]
        self.physical.update(&mut volumes, elapsed);
        volumes.sort_by(|a, b| a.label.cmp(&b.label));
        volumes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rates_split_traffic_and_skip_a_reset_or_missing_device() {
        let previous = (1000, 2000);
        let sample = rates((1100, 2400), previous, 2.).unwrap();
        assert_eq!(sample.read, 50.);
        assert_eq!(sample.write, 200.);
        assert_eq!(sample.total(), 250.);
        assert_eq!(rates(previous, previous, 1.), Some(IoRates::default()));
        assert!(rates((0, 0), (0, 0), 2.).is_none());
        assert!(rates((999, 3000), previous, 1.).is_none());
        assert!(rates((1100, 2400), previous, 0.).is_none());
    }
}
