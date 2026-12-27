//! One read-only process snapshot covers working sets and CPU time, including
//! processes for which Windows does not grant an individual query handle.
use crate::platform::{ProcessCounters, ProcessFacts};
use windows_sys::{
    Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation},
    Win32::{
        Foundation::STATUS_INFO_LENGTH_MISMATCH,
        System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION,
    },
};

pub(super) fn collect(facts: &mut ProcessFacts) -> bool {
    let Some((snapshot, len)) = query() else {
        return false;
    };
    let mut at = 0usize;
    loop {
        if at + size_of::<SYSTEM_PROCESS_INFORMATION>() > len {
            return false;
        }
        // Read a copy of the fixed-size header. No pointers returned in the buffer are followed.
        let entry = unsafe {
            snapshot
                .as_ptr()
                .cast::<u8>()
                .add(at)
                .cast::<SYSTEM_PROCESS_INFORMATION>()
                .read_unaligned()
        };
        let pid = entry.UniqueProcessId as usize as u32;
        facts.threads.insert(pid, entry.NumberOfThreads as usize);
        // NT's creation, user, kernel times are at offsets 24, 32, 40 within Reserved1.
        let clock =
            |offset| u64::from_le_bytes(entry.Reserved1[offset..offset + 8].try_into().unwrap());
        let creation = clock(24);
        if pid != 0 && creation >= 116_444_736_000_000_000 {
            facts.counters.insert(
                pid,
                ProcessCounters {
                    creation,
                    cpu_100ns: clock(32).saturating_add(clock(40)),
                    memory: entry.WorkingSetSize as u64,
                    read: entry.Reserved7[3].max(0) as u64,
                    written: entry.Reserved7[4].max(0) as u64,
                },
            );
        }
        let offset = entry.NextEntryOffset as usize;
        if offset == 0 {
            break;
        }
        if offset < size_of::<SYSTEM_PROCESS_INFORMATION>() || offset > len - at {
            return false;
        }
        at += offset;
    }
    true
}

fn query() -> Option<(Vec<u64>, usize)> {
    let mut capacity = 1024 * 1024usize;
    for _ in 0..5 {
        if capacity > 128 * 1024 * 1024 {
            return None;
        }
        let mut data = vec![0u64; capacity.div_ceil(8)];
        let mut len = 0u32;
        let result = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                data.as_mut_ptr().cast(),
                capacity as u32,
                &mut len,
            )
        };
        if result == STATUS_INFO_LENGTH_MISMATCH {
            capacity = (len as usize).saturating_add(128 * 1024);
        } else if result == 0 && len as usize <= capacity {
            return Some((data, len as usize));
        } else {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_snapshot_has_a_working_set_and_precise_identity() {
        let mut facts = ProcessFacts::default();
        assert!(collect(&mut facts));
        let own = &facts.counters[&std::process::id()];
        assert!(own.memory > 0);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let started = own.creation / 10_000_000 - 11_644_473_600;
        assert!(started <= now && now - started < 3600);
    }
}
