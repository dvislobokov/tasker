//! Tasker's platform data and background work, independent of the windowing backend.
pub mod data;
pub mod environments;
mod gpu;
pub mod i18n;
#[cfg(any(windows, test))]
mod icon_contrast;
pub mod inspect;
pub mod monitor;
pub mod platform;
pub mod prefs;
mod probe;
mod storage;
pub mod thermal;
mod traffic;
pub mod worker;
