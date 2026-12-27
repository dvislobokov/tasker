//! Tasker's platform data and background work, independent of the windowing backend.
pub mod data;
mod gpu;
pub mod i18n;
#[cfg(any(windows, test))]
mod icon_contrast;
pub mod monitor;
pub mod platform;
pub mod prefs;
mod storage;
pub mod worker;
