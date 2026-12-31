//! Sensors are read on demand on a background thread. In particular WMI can
//! be slow or forbidden; a missing reading must not become a CPU reading of 0.
use crate::data::GpuId;

#[derive(Debug)]
pub struct Sensor {
    pub label: String,
    pub celsius: f32,
    pub critical: Option<f32>,
}

fn valid(value: f32) -> bool {
    (-60.0..=180.0).contains(&value)
}

pub fn read(gpus: &[(GpuId, String)]) -> Vec<Sensor> {
    let mut sensors = Vec::new();
    if let Ok(parts) = sysinfo::Components::new_with_refreshed_list() {
        for part in &parts {
            if let Some(celsius) = part.temperature().filter(|v| valid(*v)) {
                sensors.push(Sensor {
                    label: part.label().to_string(),
                    celsius,
                    critical: part.critical().filter(|v| valid(*v) && *v > 0.),
                });
            }
        }
    }
    #[cfg(windows)]
    {
        for (id, name) in gpus {
            if let Some(celsius) = gpu_temperature(*id) {
                sensors.push(Sensor {
                    label: name.clone(),
                    celsius,
                    critical: None,
                });
            }
        }
        // Hardware monitor providers expose CPU package/core readings on PCs
        // where the firmware supplies only ACPI zone names.
        hardware_monitor(&mut sensors);
    }
    #[cfg(not(windows))]
    let _ = gpus;
    sensors.sort_by(|a, b| a.label.cmp(&b.label));
    sensors
}

#[cfg(windows)]
fn hardware_monitor(sensors: &mut Vec<Sensor>) {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Reading {
        name: String,
        value: Option<f32>,
    }
    for source in [r"ROOT\LibreHardwareMonitor", r"ROOT\OpenHardwareMonitor"] {
        let Ok(connection) = wmi::WMIConnection::with_namespace_path(source) else {
            continue;
        };
        let Ok(values) = connection.raw_query::<Reading>(
            "SELECT Name, Value FROM Sensor WHERE SensorType = 'Temperature'",
        ) else {
            continue;
        };
        for part in values {
            if let Some(celsius) = part.value.filter(|v| valid(*v)) {
                sensors.push(Sensor {
                    label: part.name,
                    celsius,
                    critical: None,
                });
            }
        }
        break;
    }
}

#[cfg(windows)]
fn gpu_temperature(id: GpuId) -> Option<f32> {
    use windows_sys::{Wdk::Graphics::Direct3D::*, Win32::Foundation::LUID};
    let mut open = D3DKMT_OPENADAPTERFROMLUID {
        AdapterLuid: LUID {
            LowPart: id.0 as u32,
            HighPart: (id.0 >> 32) as i32,
        },
        hAdapter: 0,
    };
    let mut data = D3DKMT_ADAPTER_PERFDATA {
        PhysicalAdapterIndex: id.1,
        ..Default::default()
    };
    // SAFETY: the LUID comes from DXGI. The private buffer is writable, sized
    // for the selected info class, and outlives the synchronous KMT call.
    let status = unsafe {
        if D3DKMTOpenAdapterFromLuid(&mut open) < 0 {
            return None;
        }
        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: open.hAdapter,
            Type: KMTQAITYPE_ADAPTERPERFDATA,
            pPrivateDriverData: std::ptr::addr_of_mut!(data).cast(),
            PrivateDriverDataSize: size_of_val(&data) as u32,
        };
        let status = D3DKMTQueryAdapterInfo(&mut query);
        D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
            hAdapter: open.hAdapter,
        });
        status
    };
    let celsius = data.Temperature as f32 / 10.;
    (status >= 0 && data.Temperature != 0 && valid(celsius)).then_some(celsius)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "queries local hardware and optional sensor providers"]
    fn available_hardware_returns_valid_readings() {
        let mut gpu = crate::gpu::Sampler::new();
        let adapters = gpu
            .sample()
            .into_iter()
            .map(|g| (g.id, g.name))
            .collect::<Vec<_>>();
        let sensors = read(&adapters);
        println!(
            "{} GPU adapters, {} sensor readings",
            adapters.len(),
            sensors.len()
        );
        assert!(sensors.iter().all(|sensor| valid(sensor.celsius)));
    }

    #[test]
    fn sentinel_values_do_not_look_like_real_temperatures() {
        for missing in [f32::NAN, f32::INFINITY, -273.15, 255., 65535.] {
            assert!(!valid(missing));
        }
        assert!(valid(60.5));
    }
}
