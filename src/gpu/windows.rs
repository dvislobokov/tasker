//! DXGI supplies adapter identity and capacity. PDH supplies system-wide usage.
use crate::data::{Gpu, GpuId};
use crate::i18n::text as tr;
use crate::platform::pdh::{Counter, Query};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};

fn adapters() -> Vec<Gpu> {
    let mut list = Vec::new();
    // The local COM wrappers release the factory and adapters before returning.
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return list;
    };
    for index in 0.. {
        let Ok(device) = (unsafe { factory.EnumAdapters1(index) }) else {
            break;
        };
        let Ok(desc) = (unsafe { device.GetDesc1() }) else {
            continue;
        };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let luid = desc.AdapterLuid;
        let end = desc
            .Description
            .iter()
            .position(|&n| n == 0)
            .unwrap_or(desc.Description.len());
        list.push(Gpu {
            id: GpuId(((luid.HighPart as u64) << 32) | luid.LowPart as u64, 0),
            name: String::from_utf16_lossy(&desc.Description[..end])
                .trim()
                .to_owned(),
            capacity: (desc.DedicatedVideoMemory > 0).then_some(desc.DedicatedVideoMemory as u64),
            ..Default::default()
        });
    }
    list
}

struct Counters {
    query: Query,
    engines: Counter,
    dedicated: Counter,
    shared: Counter,
}

impl Counters {
    fn open() -> Option<Self> {
        let query = Query::open()?;
        let engines = query.add(r"\GPU Engine(*)\Utilization Percentage");
        let dedicated = query.add(r"\GPU Adapter Memory(*)\Dedicated Usage");
        let shared = query.add(r"\GPU Adapter Memory(*)\Shared Usage");
        (engines.available() || dedicated.available() || shared.available()).then_some(Self {
            query,
            engines,
            dedicated,
            shared,
        })
    }
}
// "pid_123_luid_0x00000000_0x0000abcd_phys_0_eng_1_engtype_3D"
fn instance(name: &str) -> Option<(GpuId, Option<u32>, &str)> {
    let (prefix, luid) = name.split_once("luid_")?;
    let pid = if prefix.is_empty() {
        None
    } else {
        Some(
            prefix
                .strip_prefix("pid_")?
                .strip_suffix('_')?
                .parse()
                .ok()?,
        )
    };
    let (high, low) = luid.split_once('_')?;
    let (low, rest) = low.split_once("_phys_")?;
    let hex = |s: &str| {
        u32::from_str_radix(s.strip_prefix("0x")?, 16)
            .ok()
            .map(u64::from)
    };
    let (node, tail) = rest.split_once('_').unwrap_or((rest, ""));
    Some((
        GpuId(hex(high)? << 32 | hex(low)?, node.parse().ok()?),
        pid,
        tail,
    ))
}

fn engine_type(kind: &str) -> String {
    match kind {
        "VideoDecode" => tr::video_decode(),
        "VideoEncode" => tr::video_encode(),
        "VideoProcessing" => tr::video_processing(),
        "Copy" => tr::copy_engine(),
        "Compute" => tr::compute(),
        other => other,
    }
    .to_owned()
}

#[derive(Default)]
struct Activity {
    engines: BTreeMap<u32, (String, f32)>,
}

impl Activity {
    fn add(&mut self, gpu: &mut Gpu, pid: u32, engine: &str, load: f32) {
        let Some((index, kind)) = engine
            .strip_prefix("eng_")
            .and_then(|s| s.split_once("_engtype_"))
        else {
            return;
        };
        let Ok(index) = index.parse::<u32>() else {
            return;
        };
        let value = load.min(100.);
        let (_, total) = self
            .engines
            .entry(index)
            .or_insert_with(|| (engine_type(kind), 0.));
        *total = (*total + value).min(100.);
        let levels = gpu.processes.entry(pid).or_default();
        if value > 0. {
            levels.push((index, value));
        }
    }

    fn finish(self, gpu: &mut Gpu) {
        // Processes time-share one engine; different engines can work concurrently.
        gpu.engines = self.engines.into_values().collect();
        gpu.busy = gpu.engines.iter().map(|(_, v)| *v).reduce(f32::max);
    }
}

pub(crate) struct Sampler {
    devices: Vec<Gpu>,
    query: Option<Counters>,
    refreshed: Instant,
    primed: bool,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            devices: adapters(),
            query: Counters::open(),
            refreshed: Instant::now(),
            primed: false,
        }
    }

    pub fn sample(&mut self) -> Vec<Gpu> {
        if self.refreshed.elapsed() >= Duration::from_secs(60) {
            self.devices = adapters();
            if self.query.is_none() {
                self.query = Counters::open();
            }
            self.refreshed = Instant::now();
        }
        let mut devices = self.devices.clone();
        let Some(query) = self.query.as_mut() else {
            return devices;
        };
        if !query.query.collect() {
            self.primed = false;
            return devices;
        }
        // Skip the software adapter exposed through PDH. Match physical nodes by LUID,
        // never by enumeration position or amount of installed memory.
        let mut find = |id: GpuId| {
            if let Some(i) = devices.iter().position(|g| g.id == id) {
                return Some(i);
            }
            let mut gpu = if self.devices.is_empty() {
                Gpu {
                    name: format!("GPU {}", devices.len()),
                    ..Default::default()
                }
            } else {
                self.devices.iter().find(|g| g.id.0 == id.0)?.clone()
            };
            gpu.id = id;
            devices.push(gpu);
            Some(devices.len() - 1)
        };
        let mut readings = Vec::new();
        for (counter, dedicated) in [(query.dedicated, true), (query.shared, false)] {
            query.query.values(counter, |name, value| {
                if let Some((id, None, _)) = instance(name)
                    && let Some(i) = find(id)
                {
                    readings.push((i, dedicated, value as u64));
                }
            });
        }
        for (i, dedicated, bytes) in readings {
            if dedicated {
                devices[i].dedicated = Some(bytes);
            } else {
                devices[i].shared = Some(bytes);
            }
        }
        if self.primed {
            let mut activity: Vec<_> = devices.iter().map(|_| Activity::default()).collect();
            query.query.values(query.engines, |name, value| {
                if let Some((id, Some(pid), tail)) = instance(name)
                    && let Some(i) = devices.iter().position(|g| g.id == id)
                {
                    activity[i].add(&mut devices[i], pid, tail, value as f32);
                }
            });
            for (load, device) in activity.into_iter().zip(&mut devices) {
                load.finish(device);
            }
        }
        self.primed = true;
        devices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_halves_of_luid_and_physical_node_identify_the_adapter() {
        let id = GpuId(0xffff_ffff_0000_1234, 2);
        assert_eq!(
            instance("luid_0xffffffff_0x00001234_phys_2"),
            Some((id, None, ""))
        );
        assert_eq!(
            instance("pid_345_luid_0xffffffff_0x00001234_phys_2_eng_0_engtype_3D"),
            Some((id, Some(345), "eng_0_engtype_3D"))
        );
        assert!(instance("pid_bad_luid_0x0_0x1_phys_0").is_none());
        assert!(instance("_Total").is_none());
    }

    #[test]
    fn sums_processes_per_engine_and_reports_the_busiest_engine() {
        let mut gpu = Gpu::default();
        let mut load = Activity::default();
        load.add(&mut gpu, 2, "eng_0_engtype_3D", 21.);
        load.add(&mut gpu, 3, "eng_0_engtype_3D", 36.);
        load.add(&mut gpu, 2, "eng_1_engtype_Copy", 40.);
        load.add(&mut gpu, 4, "eng_2_engtype_Copy", 0.);
        load.finish(&mut gpu);
        assert_eq!(gpu.busy, Some(57.));
        assert_eq!(gpu.process_busy(2), Some(40.));
        assert_eq!(gpu.process_busy(3), Some(36.));
        assert_eq!(gpu.process_busy(4), Some(0.));
        assert_eq!(gpu.process_busy(5), None);
    }
}
