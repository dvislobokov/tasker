use super::rates;
use crate::data::{Drive, DriveHealth};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct Sampler {
    previous: HashMap<u64, Counters>,
}

struct Counters {
    bytes: (u64, u64),
    operations: u64,
    wait_ms: u64,
    busy_ms: u64,
}

impl Counters {
    fn parse(line: &str) -> Option<Self> {
        // Linux reports sectors in 512-byte units, regardless of the native sector size.
        let mut fields = line.split_whitespace();
        let mut next = || fields.next()?.parse::<u64>().ok();
        let reads = next()?;
        next()?;
        let read = next()?.checked_mul(512)?;
        let read_ms = next()?;
        let writes = next()?;
        next()?;
        let write = next()?.checked_mul(512)?;
        let write_ms = next()?;
        next()?;
        let busy_ms = next()?;
        Some(Self {
            bytes: (read, write),
            operations: reads.checked_add(writes)?,
            wait_ms: read_ms.checked_add(write_ms)?,
            busy_ms,
        })
    }

    fn update(&self, prev: &Counters, elapsed: f64, drive: &mut Drive) {
        if elapsed < 0.1 {
            return;
        }
        if let Some(io) = rates(self.bytes, prev.bytes, elapsed) {
            drive.rates = Some(io);
        }
        drive.busy = self
            .busy_ms
            .checked_sub(prev.busy_ms)
            .map(|ms| (ms as f64 / (10. * elapsed)).min(100.));
        if let Some(ops) = self.operations.checked_sub(prev.operations) {
            drive.iops = Some(ops as f64 / elapsed);
            if ops > 0 {
                drive.latency_ms = self
                    .wait_ms
                    .checked_sub(prev.wait_ms)
                    .map(|ms| ms as f64 / ops as f64);
            }
        }
    }
}

impl Sampler {
    pub fn update(&mut self, volumes: &mut Vec<Drive>, elapsed: f64) {
        let mut counters = HashMap::new();
        let mut seen = HashSet::new();
        volumes.retain_mut(|drive| {
            let Ok(meta) = fs::metadata(&drive.label) else {
                return true;
            };
            // A bind-mounted file (e.g. /etc/hostname in a container) is not
            // another drive. Exclude it before it claims the device number.
            if !meta.is_dir() {
                return false;
            }
            let dev = meta.dev();
            let major = libc::major(dev);
            let minor = libc::minor(dev);
            if major == 0 {
                return true;
            }
            if !seen.insert(dev) {
                return false;
            }
            let dir = PathBuf::from(format!("/sys/dev/block/{major}:{minor}"));
            let Ok(text) = fs::read_to_string(dir.join("stat")) else {
                return true;
            };
            let Some(current) = Counters::parse(&text) else {
                return true;
            };
            if let Some(previous) = self.previous.get(&drive.id) {
                current.update(previous, elapsed, drive);
            }
            counters.insert(drive.id, current);
            let device = if dir.join("partition").exists() {
                dir.join("../device")
            } else {
                dir.join("device")
            };
            if let Ok(model) = fs::read_to_string(device.join("model")) {
                drive.model = model.trim().to_owned();
            }
            // "running" reports a working transport, not a SMART self-test.
            if let Ok(state) = fs::read_to_string(device.join("state"))
                && matches!(state.trim(), "offline" | "blocked" | "quiesce" | "deleted")
            {
                drive.health = Some(DriveHealth::Offline);
            }
            true
        });
        self.previous = counters;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_mounts_do_not_appear_as_devices() {
        let mut volumes = vec![
            Drive {
                label: std::env::current_exe()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                ..Default::default()
            },
            Drive {
                label: "/".into(),
                ..Default::default()
            },
        ];
        Sampler::default().update(&mut volumes, 1.);
        assert_eq!(volumes.len(), 1);
        assert_eq!(volumes[0].label, "/");
    }

    #[test]
    fn block_counters_report_bytes_busy_time_iops_and_latency() {
        let first = Counters::parse("10 0 2 300 20 1 4 200 0 500 1").unwrap();
        let second = Counters::parse("12 0 6 308 24 1 6 204 0 800 2 0 0").unwrap();
        let mut drive = Drive::default();
        second.update(&first, 2., &mut drive);
        assert_eq!(drive.rates.unwrap().read, 1024.);
        assert_eq!(drive.rates.unwrap().write, 512.);
        assert_eq!(drive.busy, Some(15.));
        assert_eq!(drive.iops, Some(3.));
        assert_eq!(drive.latency_ms, Some(2.));
        assert!(Counters::parse("garbage").is_none());
    }
}
