//! Performance Data Helper. Queries and their buffers stay on the sampler thread.
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Performance::*;

#[derive(Clone, Copy)]
pub(crate) struct Counter(PDH_HCOUNTER);

impl Counter {
    pub fn available(self) -> bool {
        !self.0.is_null()
    }
}

pub(crate) struct Query {
    handle: PDH_HQUERY,
    scratch: Vec<PDH_FMT_COUNTERVALUE_ITEM_W>,
}

impl Drop for Query {
    fn drop(&mut self) {
        // Closing the query releases all the associated counters.
        unsafe {
            PdhCloseQuery(self.handle);
        }
    }
}

impl Query {
    pub fn open() -> Option<Self> {
        let mut handle = null_mut();
        if unsafe { PdhOpenQueryW(null(), 0, &mut handle) } != 0 {
            return None;
        }
        Some(Self {
            handle,
            scratch: Vec::new(),
        })
    }

    pub fn add(&self, path: &str) -> Counter {
        let wide: Vec<_> = path.encode_utf16().chain([0]).collect();
        let mut item = null_mut();
        if unsafe { PdhAddEnglishCounterW(self.handle, wide.as_ptr(), 0, &mut item) } == 0 {
            Counter(item)
        } else {
            Counter(null_mut())
        }
    }

    pub fn collect(&self) -> bool {
        unsafe { PdhCollectQueryData(self.handle) == 0 }
    }

    pub fn values(&mut self, counter: Counter, mut on_value: impl FnMut(&str, f64)) {
        let counter = counter.0;
        if counter.is_null() {
            return;
        }
        // PDH writes the items and their UTF-16 instance names into the same aligned buffer.
        // Query the size afresh if new instances appear during the read.
        for _ in 0..3 {
            let (mut bytes, mut count) = (0, 0);
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    null_mut(),
                )
            };
            if status != PDH_MORE_DATA || bytes == 0 || bytes > 64 * 1024 * 1024 {
                return;
            }
            let slots = (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>());
            self.scratch.resize(slots, Default::default());
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    self.scratch.as_mut_ptr(),
                )
            };
            if status == PDH_MORE_DATA {
                continue;
            }
            if status != 0 || count as usize > slots {
                return;
            }
            let start = self.scratch.as_ptr() as usize;
            let end = start + size_of_val(self.scratch.as_slice());
            for item in &self.scratch[..count as usize] {
                if !matches!(
                    item.FmtValue.CStatus,
                    PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
                ) {
                    continue;
                }
                let pos = item.szName as usize;
                if !(start..end).contains(&pos) || !item.szName.is_aligned() {
                    continue;
                }
                // The buffer remains alive and immutable throughout this callback.
                let name = unsafe { std::slice::from_raw_parts(item.szName, (end - pos) / 2) };
                let Some(len) = name.iter().position(|&n| n == 0) else {
                    continue;
                };
                let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                if value.is_finite() && value >= 0. {
                    on_value(&String::from_utf16_lossy(&name[..len]), value);
                }
            }
            return;
        }
    }
}
