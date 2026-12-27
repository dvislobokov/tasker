use super::wide;
use crate::data::{Event, Level, Service};
use crate::i18n::text as tr;
use anyhow::{Result, bail};
use chrono::DateTime;
use std::collections::HashMap;
use std::io;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_ITEMS},
    System::EventLog::*,
};

struct Evt(EVT_HANDLE);
impl Drop for Evt {
    fn drop(&mut self) {
        unsafe {
            EvtClose(self.0);
        }
    }
}
impl Evt {
    fn new(raw: EVT_HANDLE) -> io::Result<Self> {
        if raw == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(Evt(raw))
        }
    }
}

fn read_utf16(mut call: impl FnMut(*mut u16, u32, &mut u32) -> i32, unit: u32) -> Option<String> {
    let mut buffer = vec![0u16; 2048];
    let mut used = 0;
    for _ in 0..2 {
        if call(buffer.as_mut_ptr(), buffer.len() as u32 * unit, &mut used) != 0 {
            let count = (used / unit) as usize;
            return Some(String::from_utf16_lossy(
                buffer.get(..count.saturating_sub(1))?,
            ));
        }
        if io::Error::last_os_error().raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32)
            || used > 2_097_152
        {
            return None;
        }
        buffer.resize(used.div_ceil(unit) as usize, 0);
    }
    None
}

fn read_event(handle: &Evt, publishers: &mut HashMap<String, Option<Evt>>) -> Option<Event> {
    let xml = read_utf16(
        |buffer, size, count| unsafe {
            EvtRender(
                0,
                handle.0,
                EvtRenderEventXml,
                size,
                buffer.cast(),
                count,
                &mut 0,
            )
        },
        2,
    )?;
    let document = roxmltree::Document::parse(&xml).ok()?;
    let system = document.descendants().find(|n| n.has_tag_name("System"))?;
    let field = |tag: &str| system.children().find(|n| n.has_tag_name(tag));
    let source = field("Provider")?.attribute("Name")?.to_owned();
    let millis = DateTime::parse_from_rfc3339(field("TimeCreated")?.attribute("SystemTime")?)
        .ok()?
        .timestamp_millis();
    let level = match field("Level").and_then(|n| n.text()) {
        Some("1" | "2") => Level::Error,
        Some("3") => Level::Warn,
        _ => Level::Info,
    };
    let pid = field("Execution")
        .and_then(|n| n.attribute("ProcessID"))
        .and_then(|s| s.parse().ok())
        .filter(|v| *v != 0);
    let meta = publishers.entry(source.clone()).or_insert_with(|| {
        Evt::new(unsafe { EvtOpenPublisherMetadata(0, wide(&source).as_ptr(), null(), 0, 0) }).ok()
    });
    let text = meta.as_ref().and_then(|meta| {
        read_utf16(
            |buffer, size, used| unsafe {
                EvtFormatMessage(
                    meta.0,
                    handle.0,
                    0,
                    0,
                    null(),
                    EvtFormatMessageEvent,
                    size,
                    buffer,
                    used,
                )
            },
            1,
        )
    });
    let message = text.filter(|v| !v.trim().is_empty()).unwrap_or_else(|| {
        let id = field("EventID").and_then(|v| v.text()).unwrap_or_default();
        let data = document
            .descendants()
            .filter(|n| n.has_tag_name("Data"))
            .filter_map(|n| n.text())
            .collect::<Vec<_>>()
            .join(" · ");
        tr::event_description(id, data)
    });
    Some(Event {
        source,
        level,
        pid,
        millis,
        message: message.trim().to_owned(),
    })
}

fn literal(s: &str) -> Result<String> {
    if !s.contains('\'') {
        Ok(format!("'{s}'"))
    } else if !s.contains('"') {
        Ok(format!("\"{s}\""))
    } else {
        bail!(tr::invalid_log_filter())
    }
}

fn read_channel(channel: &str, filter: &str, max: usize) -> Result<Vec<Event>> {
    let query = Evt::new(unsafe {
        EvtQuery(
            0,
            wide(channel).as_ptr(),
            wide(filter).as_ptr(),
            EvtQueryChannelPath | EvtQueryReverseDirection,
        )
    })?;
    let mut publishers = HashMap::new();
    let mut events = Vec::new();
    let mut remaining = max;
    while remaining > 0 {
        let mut batch = [0; 32];
        let mut returned = 0;
        if unsafe {
            EvtNext(
                query.0,
                remaining.min(batch.len()) as u32,
                batch.as_mut_ptr(),
                3000,
                0,
                &mut returned,
            )
        } == 0
        {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(ERROR_NO_MORE_ITEMS as i32) {
                break;
            }
            return Err(err.into());
        }
        if returned == 0 {
            break;
        }
        remaining -= returned as usize;
        for &raw in &batch[..returned as usize] {
            if let Some(e) = read_event(&Evt(raw), &mut publishers) {
                events.push(e);
            }
        }
    }
    Ok(events)
}

pub fn events(service: Option<&Service>) -> Result<Vec<Event>> {
    let (system, app, limit) = if let Some(s) = service {
        let name = literal(&s.name)?;
        let title = literal(&s.title)?;
        let provider = format!("Provider[@Name={name} or @Name={title}]");
        let matches = format!("EventData[Data={name} or Data={title}]");
        (
            format!(
                "*[System[{provider}] or (System[Provider[@Name='Service Control Manager']] and {matches})]"
            ),
            format!("*[System[{provider}]]"),
            100,
        )
    } else {
        ("*".into(), "*".into(), 200)
    };
    let mut list = read_channel("System", &system, limit)?;
    list.extend(read_channel("Application", &app, limit)?);
    list.sort_by_key(|e| std::cmp::Reverse(e.millis));
    list.truncate(limit);
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xpath_service_values_are_quoted() {
        assert_eq!(literal("one's service").unwrap(), "\"one's service\"");
        assert!(literal("x' or @Name=\"").is_err());
    }
}
