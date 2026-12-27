//! AMD and other DRM drivers can expose read-only counters in sysfs.
//! NVML is loaded dynamically when the NVIDIA driver is installed.
use crate::data::{Gpu, GpuId};
use nvml_wrapper::Nvml;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) struct Sampler {
    nvml: Option<Nvml>,
    cards: Vec<Card>,
    refreshed: Instant,
}

struct Card {
    device: PathBuf,
    id: GpuId,
    name: String,
    nvidia: bool,
}

fn text(device: &Path, key: &str) -> Option<String> {
    let value = fs::read_to_string(device.join(key)).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn number(device: &Path, key: &str) -> Option<u64> {
    text(device, key)?.parse().ok()
}

fn discover(root: &Path) -> Vec<Card> {
    let mut cards = Vec::new();
    let Ok(items) = fs::read_dir(root) else {
        return cards;
    };
    for entry in items.flatten() {
        let file = entry.file_name();
        let Some(index) = file
            .to_str()
            .and_then(|s| s.strip_prefix("card"))
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let device = entry.path().join("device");
        let vendor = text(&device, "vendor");
        let brand = match vendor.as_deref() {
            Some("0x1002") => "AMD Radeon",
            Some("0x8086") => "Intel Graphics",
            Some("0x10de") => "NVIDIA",
            _ if device.join("gpu_busy_percent").is_file() => "GPU",
            _ => continue,
        };
        let name = text(&device, "product_name").unwrap_or_else(|| {
            text(&device, "device")
                .map(|id| format!("{brand} · {id}"))
                .unwrap_or_else(|| format!("{brand} · card{index}"))
        });
        cards.push(Card {
            device,
            id: GpuId(0, index),
            name,
            nvidia: brand == "NVIDIA",
        });
    }
    cards.sort_by_key(|card| card.id);
    cards
}

impl Card {
    fn sample(&self) -> Gpu {
        Gpu {
            id: self.id,
            name: self.name.clone(),
            busy: number(&self.device, "gpu_busy_percent")
                .filter(|v| *v <= 100)
                .map(|v| v as f32),
            dedicated: number(&self.device, "mem_info_vram_used"),
            capacity: number(&self.device, "mem_info_vram_total").filter(|v| *v > 0),
            ..Default::default()
        }
    }
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            nvml: Nvml::init().ok(),
            cards: discover(Path::new("/sys/class/drm")),
            refreshed: Instant::now(),
        }
    }

    pub fn sample(&mut self) -> Vec<Gpu> {
        if self.refreshed.elapsed() >= Duration::from_secs(60) {
            self.cards = discover(Path::new("/sys/class/drm"));
            if self.nvml.is_none() && self.cards.iter().any(|c| c.nvidia) {
                self.nvml = Nvml::init().ok();
            }
            self.refreshed = Instant::now();
        }
        let mut devices = Vec::new();
        if let Some(nvml) = &self.nvml {
            for index in 0..nvml.device_count().unwrap_or_default() {
                let Ok(device) = nvml.device_by_index(index) else {
                    continue;
                };
                let memory = device.memory_info().ok();
                let id = device
                    .pci_info()
                    .map(|pci| GpuId(1 + pci.domain as u64, (pci.bus << 8) | pci.device))
                    .unwrap_or(GpuId(u64::MAX, index));
                devices.push(Gpu {
                    id,
                    name: device
                        .name()
                        .unwrap_or_else(|_| format!("NVIDIA · {index}")),
                    busy: device
                        .utilization_rates()
                        .ok()
                        .filter(|v| v.gpu <= 100)
                        .map(|v| v.gpu as f32),
                    dedicated: memory.as_ref().map(|m| m.used),
                    capacity: memory.map(|m| m.total).filter(|v| *v > 0),
                    ..Default::default()
                });
            }
        }
        let nvml_available = !devices.is_empty();
        devices.extend(
            self.cards
                .iter()
                .filter(|card| !card.nvidia || !nvml_available)
                .map(Card::sample),
        );
        devices
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drm_reads_real_units_excludes_connectors_and_keeps_unknown_sensors_empty() {
        let root = std::env::temp_dir().join(format!("tasker-drm-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("card2/device");
        fs::create_dir_all(&path).unwrap();
        fs::create_dir(root.join("card2-DP-1")).unwrap();
        for (name, value) in [
            ("vendor", "0x1002\n"),
            ("product_name", "Example Radeon\n"),
            ("gpu_busy_percent", "31\n"),
            ("mem_info_vram_total", "8589934592"),
            ("mem_info_vram_used", "1048576"),
        ] {
            fs::write(path.join(name), value).unwrap();
        }
        let cards = discover(&root);
        assert_eq!(cards.len(), 1);
        let gpu = cards[0].sample();
        assert_eq!(gpu.name, "Example Radeon");
        assert_eq!(gpu.busy, Some(31.));
        assert_eq!(gpu.capacity, Some(8 << 30));
        assert_eq!(gpu.dedicated, Some(1 << 20));
        fs::write(path.join("gpu_busy_percent"), "255").unwrap();
        assert_eq!(cards[0].sample().busy, None);
        fs::remove_dir_all(&root).unwrap();
    }
}
