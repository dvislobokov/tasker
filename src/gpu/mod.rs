//! Device telemetry is sampled on the monitor thread. An unavailable sensor stays unknown.
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(super) use windows::Sampler;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(super) use linux::Sampler;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(super) use macos::Sampler;
