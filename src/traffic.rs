//! OS byte counters are cumulative. Difference each flow independently, then
//! sum the deltas per process. Closing a large connection must not hide a
//! download on another connection or move traffic to a reused PID.
use crate::data::{ProcessKey, Sample, Transfer};
use netstat2::SocketInfo;
use std::collections::HashMap;
use std::time::Instant;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(test, target_os = "macos"))]
mod nettop;
#[cfg(windows)]
pub(crate) mod windows;
#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(windows)]
use windows as os;

#[derive(Clone, Copy, Default)]
struct Bytes {
    received: u64,
    sent: u64,
}

impl Bytes {
    fn rate(self, old: Self, elapsed: f64) -> Option<Transfer> {
        if elapsed < 0.1 {
            return None;
        }
        Some(Transfer {
            received: self.received.checked_sub(old.received)? as f64 / elapsed,
            sent: self.sent.checked_sub(old.sent)? as f64 / elapsed,
        })
    }
}

pub(crate) struct Batch {
    at: Instant,
    counters: Vec<(u32, os::Id, Bytes)>,
    warning: Option<&'static str>,
}

impl Batch {
    fn new() -> Self {
        Self {
            at: Instant::now(),
            counters: Vec::new(),
            warning: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Sampler {
    source: os::Source,
    previous: HashMap<(ProcessKey, os::Id), Bytes>,
    last: Option<Instant>,
}

impl Sampler {
    pub fn collect(&mut self, sockets: &[SocketInfo]) -> Option<Batch> {
        self.source.read(sockets)
    }

    pub fn apply(&mut self, batch: Option<Batch>, sample: &mut Sample) {
        let Some(batch) = batch else { return };
        sample.transfer_warning = batch.warning;
        let elapsed = self
            .last
            .replace(batch.at)
            .map(|prev| batch.at.saturating_duration_since(prev).as_secs_f64())
            .unwrap_or_default();
        let mut next = HashMap::with_capacity(batch.counters.len());
        for (pid, id, counter) in batch.counters {
            let Some(process) = sample.by_pid(pid) else {
                continue;
            };
            let key = process.key;
            if key.started == 0 {
                continue;
            }
            let connection = (key, id);
            if let Some(old) = self.previous.get(&connection)
                && let Some(rate) = counter.rate(*old, elapsed)
            {
                let total = sample.transfers.entry(key).or_default();
                total.received += rate.received;
                total.sent += rate.sent;
            }
            next.insert(connection, counter);
        }
        self.previous = next;
        for process in &mut sample.processes {
            process.usage.network = sample
                .transfers
                .get(&process.key)
                .map(|r| r.received + r.sent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn closed_flow_and_pid_reuse_do_not_corrupt_active_rates() {
        use crate::data::{Kind, Process, Usage};
        use std::time::Duration;
        let mut reader = Sampler::default();
        let now = Instant::now();
        let mut observe = |seconds, started, flows: &[(u16, u64)]| {
            let key = ProcessKey { pid: 100, started };
            let mut sample = Sample {
                processes: vec![Process {
                    key,
                    parent: None,
                    name: String::new(),
                    binary: String::new(),
                    exe: None,
                    owner: String::new(),
                    kind: Kind::App,
                    usage: Usage::default(),
                    threads: None,
                    runtime: 0,
                    sockets: 2,
                    paused: false,
                    protected: false,
                }],
                ..Sample::default()
            };
            let mut batch = Batch::new();
            batch.at = now + Duration::from_secs(seconds);
            for &(id, n) in flows {
                #[cfg(windows)]
                let id = (
                    std::net::SocketAddr::from(([127, 0, 0, 1], id)),
                    std::net::SocketAddr::from(([127, 0, 0, 1], 443)),
                );
                #[cfg(target_os = "linux")]
                let id = u32::from(id);
                batch.counters.push((
                    key.pid,
                    id,
                    Bytes {
                        received: n,
                        sent: 0,
                    },
                ));
            }
            reader.apply(Some(batch), &mut sample);
            sample.processes[0].usage.network
        };
        assert_eq!(observe(0, 200, &[(1, 10000), (2, 30)]), None);
        assert_eq!(observe(2, 200, &[(1, 12000), (2, 50)]), Some(1010.));
        assert_eq!(observe(4, 200, &[(2, 90)]), Some(20.));
        assert_eq!(observe(6, 201, &[(2, 900)]), None);
        assert_eq!(observe(8, 201, &[(2, 940)]), Some(20.));
    }

    #[test]
    fn unmeasured_intervals_and_reset_counters_are_not_idle_traffic() {
        let a = Bytes {
            received: 100,
            sent: 40,
        };
        let b = Bytes {
            received: 200,
            sent: 60,
        };
        assert_eq!(
            b.rate(a, 2.),
            Some(Transfer {
                received: 50.,
                sent: 10.
            })
        );
        assert_eq!(b.rate(b, 2.), Some(Transfer::default()));
        assert_eq!(a.rate(b, 1.), None);
        assert_eq!(b.rate(a, 0.), None);
    }
}
