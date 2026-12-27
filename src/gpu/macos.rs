//! Read optional accelerator statistics without starting ioreg on each refresh.
use crate::data::{Gpu, GpuId};
use crate::i18n::text as tr;
use core_foundation::{
    base::{CFAllocatorRef, CFType, CFTypeRef, TCFType},
    data::CFData,
    dictionary::{CFDictionary, CFMutableDictionaryRef},
    number::CFNumber,
    string::{CFString, CFStringRef},
};
use std::ffi::c_char;
use std::ptr::null;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingServices(
        port: u32,
        matching: CFMutableDictionaryRef,
        iter: *mut u32,
    ) -> i32;
    fn IOIteratorNext(iter: u32) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IORegistryEntryGetRegistryEntryID(entry: u32, id: *mut u64) -> i32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: CFStringRef,
        allocator: CFAllocatorRef,
        options: u32,
    ) -> CFTypeRef;
}

struct Object(u32);

impl Drop for Object {
    fn drop(&mut self) {
        unsafe {
            IOObjectRelease(self.0);
        }
    }
}

impl Object {
    fn property(&self, name: &str) -> Option<CFType> {
        let key = CFString::new(name);
        let value = unsafe {
            IORegistryEntryCreateCFProperty(self.0, key.as_concrete_TypeRef(), null(), 0)
        };
        // This is a Create-rule reference. CFType releases it even on a failed downcast.
        (!value.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(value) })
    }

    fn model(&self) -> Option<String> {
        let model = self.property("model")?;
        if let Some(name) = model.downcast::<CFString>() {
            return Some(name.to_string());
        }
        let name = model.downcast_into::<CFData>()?;
        let text = std::str::from_utf8(name.bytes())
            .ok()?
            .trim_end_matches('\0');
        (!text.is_empty()).then(|| text.to_owned())
    }
}

fn number(stats: &CFDictionary, name: &str) -> Option<u64> {
    let key = CFString::new(name);
    let value = *stats.find(key.as_CFTypeRef())?;
    if value.is_null() {
        return None;
    }
    // Values are borrowed from the property dictionary and can have any CF type.
    let number = unsafe { CFType::wrap_under_get_rule(value) }.downcast_into::<CFNumber>()?;
    u64::try_from(number.to_i64()?).ok()
}

pub(crate) struct Sampler;

impl Sampler {
    pub fn new() -> Self {
        Self
    }

    pub fn sample(&mut self) -> Vec<Gpu> {
        let mut devices = Vec::new();
        let mut iter = 0;
        // IOKit consumes the matching dictionary, including on failure.
        let matching = unsafe { IOServiceMatching(c"IOAccelerator".as_ptr()) };
        if matching.is_null()
            || unsafe { IOServiceGetMatchingServices(0, matching, &mut iter) } != 0
            || iter == 0
        {
            return devices;
        }
        let iter = Object(iter);
        loop {
            let item = unsafe { IOIteratorNext(iter.0) };
            if item == 0 {
                break;
            }
            let device = Object(item);
            let mut id = 0;
            if unsafe { IORegistryEntryGetRegistryEntryID(item, &mut id) } != 0 {
                continue;
            }
            let mut gpu = Gpu {
                id: GpuId(id, 0),
                name: device
                    .model()
                    .unwrap_or_else(|| format!("GPU {}", devices.len())),
                ..Default::default()
            };
            if let Some(stats) = device
                .property("PerformanceStatistics")
                .and_then(|v| v.downcast_into::<CFDictionary>())
            {
                let percent = |name| number(&stats, name).filter(|n| *n <= 100).map(|n| n as f32);
                gpu.busy = percent("Device Utilization %").or_else(|| percent("GPU Activity(%)"));
                for (key, label) in [
                    ("Renderer Utilization %", tr::rendering()),
                    ("Tiler Utilization %", tr::tiler()),
                ] {
                    if let Some(load) = percent(key) {
                        gpu.engines.push((label.to_owned(), load));
                    }
                }
                // Unified memory has no separate VRAM capacity to infer from system RAM.
                gpu.dedicated = number(&stats, "vramUsedBytes");
                gpu.capacity = gpu
                    .dedicated
                    .zip(number(&stats, "vramFreeBytes"))
                    .and_then(|(used, free)| used.checked_add(free))
                    .filter(|n| *n > 0);
            }
            devices.push(gpu);
        }
        devices.sort_by_key(|gpu| gpu.id);
        devices
    }
}
