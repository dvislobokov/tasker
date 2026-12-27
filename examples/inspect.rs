//! Read-only smoke test. Never include machine names, log text or addresses in its output.
use std::time::{Duration, Instant};
use tasker::{monitor::Monitor, platform};
fn main() -> anyhow::Result<()> {
    let mut monitor = Monitor::new()?;
    let first = monitor.sample();
    std::thread::sleep(Duration::from_millis(500));
    let start = Instant::now();
    let sample = monitor.sample();
    println!(
        "processes={} cores={} interfaces={} sockets={} sample_ms={} cpu={:.1}%",
        sample.processes.len(),
        sample.host.cores,
        sample.interfaces.len(),
        sample.sockets.len(),
        start.elapsed().as_millis(),
        sample.usage.cpu
    );
    anyhow::ensure!(!first.measured && sample.measured && sample.host.total_memory > 0);
    anyhow::ensure!(sample.by_pid(std::process::id()).is_some());
    if sample.gpus.is_empty() {
        println!("gpu=unavailable");
    }
    for (index, gpu) in sample.gpus.iter().enumerate() {
        println!(
            "gpu={index} model={} busy={:?} engines={} gpu_clients={} vram_bytes={:?}/{:?} shared_bytes={:?}",
            gpu.name,
            gpu.busy,
            gpu.engines.len(),
            gpu.processes.len(),
            gpu.dedicated,
            gpu.capacity,
            gpu.shared
        );
        anyhow::ensure!(gpu.busy.is_none_or(|v| (0.0..=100.0).contains(&v)));
    }
    if sample.socket_error.is_some() {
        println!("sockets=unavailable");
    }
    for (index, drive) in sample.drives.iter().enumerate() {
        println!(
            "disk={index} model={} type={} state={:?} rates={:?} busy={:?} iops={:?} ms={:?} capacity_known={}",
            drive.model,
            drive.kind,
            drive.health,
            drive.rates,
            drive.busy,
            drive.iops,
            drive.latency_ms,
            drive.capacity > 0
        );
        anyhow::ensure!(drive.busy.is_none_or(|v| (0.0..=100.0).contains(&v)));
    }
    println!(
        "disk_counters={} readers={} writers={}",
        sample.device_io,
        sample
            .processes
            .iter()
            .filter(|p| p.usage.disk.read > 0.)
            .count(),
        sample
            .processes
            .iter()
            .filter(|p| p.usage.disk.write > 0.)
            .count()
    );
    match platform::startup() {
        Ok(items) => println!("startup={}", items.len()),
        Err(_) => println!("startup=unavailable"),
    }
    let start = Instant::now();
    let services = match platform::services() {
        Ok(services) => {
            println!(
                "services={} with_description={} with_startup_info={} read_ms={}",
                services.len(),
                services
                    .iter()
                    .filter(|s| !s.description.is_empty())
                    .count(),
                services.iter().filter(|s| s.automatic.is_some()).count(),
                start.elapsed().as_millis()
            );
            services
        }
        Err(_) => {
            println!("services=unavailable");
            Vec::new()
        }
    };
    for s in std::iter::once(None).chain(services.first().map(Some)) {
        let start = Instant::now();
        match platform::events(s) {
            Ok(rows) => println!(
                "filter={} events={} read_ms={}",
                s.is_some(),
                rows.len(),
                start.elapsed().as_millis()
            ),
            Err(_) => println!("filter={} events=unavailable", s.is_some()),
        }
    }
    Ok(())
}
