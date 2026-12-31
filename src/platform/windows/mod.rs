mod icons;
mod journal;
mod metrics;
pub(crate) mod pdh;
mod services;
mod startup;
mod tcp;

pub use tcp::{TCP_HELPER, TcpSession, run_tcp_helper};

pub use icons::{ProgramIcon, program_icon};
pub use journal::events;
pub use services::{SERVICE_HELPER, run_service_helper, service_action, services};
pub(crate) use startup::StartupTarget;
pub use startup::shortcut;
pub use startup::{STARTUP_HELPER, run_startup_helper, set_startup, startup, startup_inventory};

use super::{ProcessFacts, critical_name};
use crate::data::{Kind, ProcessAction, ProcessKey};
use crate::i18n::text as tr;
use anyhow::{Context, Result, ensure};
use std::collections::{HashMap, HashSet};
use std::io;
use std::mem::size_of;
use std::sync::{LazyLock, Mutex};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, WAIT_TIMEOUT},
    System::{Diagnostics::ToolHelp::*, Threading::*},
    UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
    },
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

struct Handle(HANDLE);
// An owned kernel handle can be transferred between the worker and the exit handler.
unsafe impl Send for Handle {}
impl Handle {
    fn new(raw: HANDLE) -> io::Result<Self> {
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(raw))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

struct Suspended(Handle);
impl Drop for Suspended {
    fn drop(&mut self) {
        // Release just Tasker's suspension count, including on partial failures.
        unsafe {
            ResumeThread(self.0.0);
        }
    }
}
static PAUSED: LazyLock<Mutex<HashMap<ProcessKey, Vec<Suspended>>>> =
    LazyLock::new(Default::default);

pub fn resume_owned() {
    PAUSED.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

unsafe extern "system" fn window_pid(hwnd: HWND, ptr: LPARAM) -> i32 {
    // EnumWindows calls synchronously, with a pointer to process_facts' set.
    unsafe {
        if IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            (*(ptr as *mut HashSet<u32>)).insert(pid);
        }
    }
    1
}

pub fn process_facts() -> ProcessFacts {
    let mut facts = ProcessFacts::default();
    unsafe {
        EnumWindows(
            Some(window_pid),
            (&mut facts.windows as *mut HashSet<u32>) as LPARAM,
        );
        if !metrics::collect(&mut facts)
            && let Ok(snapshot) = Handle::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0))
        {
            let mut entry = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut ok = Process32FirstW(snapshot.0, &mut entry);
            while ok != 0 {
                facts
                    .threads
                    .insert(entry.th32ProcessID, entry.cntThreads as usize);
                ok = Process32NextW(snapshot.0, &mut entry);
            }
        }
    }
    let mut paused = PAUSED.lock().unwrap_or_else(|e| e.into_inner());
    paused.retain(|_, threads| {
        threads
            .iter()
            .any(|t| unsafe { WaitForSingleObject(t.0.0, 0) } == WAIT_TIMEOUT)
    });
    facts.paused.extend(paused.keys().copied());
    facts
}

pub fn owner(p: &sysinfo::Process) -> Option<String> {
    let id = p.user_id()?.to_string();
    Some(match id.as_str() {
        "S-1-5-18" => "SYSTEM".into(),
        "S-1-5-19" => "LOCAL SERVICE".into(),
        "S-1-5-20" => "NETWORK SERVICE".into(),
        _ => id,
    })
}

pub fn protected(p: &sysinfo::Process) -> bool {
    p.pid().as_u32() <= 4
        || p.pid().as_u32() == std::process::id()
        || p.start_time() == 0
        || critical_name(&p.name().to_string_lossy())
}
pub fn kind(p: &sysinfo::Process, owner: &str, facts: &ProcessFacts) -> Kind {
    if facts.windows.contains(&p.pid().as_u32()) {
        return Kind::App;
    }
    if p.pid().as_u32() <= 4
        || p.exe().is_none()
        || matches!(
            owner,
            "SYSTEM" | "LOCAL SERVICE" | "NETWORK SERVICE" | "СИСТЕМА"
        )
        || p.exe().is_some_and(|p| {
            p.to_string_lossy()
                .to_ascii_lowercase()
                .contains("\\windows\\system32\\")
        })
    {
        Kind::System
    } else {
        Kind::Background
    }
}

fn checked_process(key: ProcessKey, action: ProcessAction) -> Result<Handle> {
    ensure!(
        key.pid > 4 && key.pid != std::process::id() && key.started != 0,
        tr::process_protected()
    );
    let access = PROCESS_QUERY_LIMITED_INFORMATION
        | if action == ProcessAction::Terminate {
            PROCESS_TERMINATE
        } else {
            0
        };
    unsafe {
        let handle =
            Handle::new(OpenProcess(access, 0, key.pid)).context(tr::process_inaccessible())?;
        let mut critical = 0;
        ensure!(
            IsProcessCritical(handle.0, &mut critical) != 0 && critical == 0,
            tr::critical_process()
        );
        let (mut created, mut exit, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        if GetProcessTimes(handle.0, &mut created, &mut exit, &mut kernel, &mut user) == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let ticks = ((created.dwHighDateTime as u64) << 32) | created.dwLowDateTime as u64;
        ensure!(
            ticks == key.started
                || ticks / 10_000_000 == key.started.saturating_add(11_644_473_600),
            tr::stale_pid()
        );
        let mut path = vec![0u16; 32768];
        let mut len = path.len() as u32;
        ensure!(
            QueryFullProcessImageNameW(handle.0, 0, path.as_mut_ptr(), &mut len) != 0,
            tr::process_name_failed()
        );
        let path = String::from_utf16_lossy(&path[..len as usize]);
        ensure!(
            !critical_name(path.rsplit('\\').next().unwrap_or("")),
            tr::protected_system_process()
        );
        Ok(handle)
    }
}

pub fn process_action(key: ProcessKey, action: ProcessAction) -> Result<()> {
    let handle = checked_process(key, action)?;
    let mut paused = PAUSED.lock().unwrap_or_else(|e| e.into_inner());
    super::check_action(action)?;
    match action {
        ProcessAction::Terminate => {
            if unsafe { TerminateProcess(handle.0, 1) } == 0 {
                return Err(io::Error::last_os_error().into());
            }
            paused.remove(&key);
        }
        ProcessAction::Resume => {
            ensure!(paused.remove(&key).is_some(), tr::not_suspended());
        }
        ProcessAction::Suspend => {
            ensure!(!paused.contains_key(&key), tr::already_suspended());
            let mut held = Vec::new();
            unsafe {
                let snapshot = Handle::new(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0))?;
                let mut entry = THREADENTRY32 {
                    dwSize: size_of::<THREADENTRY32>() as u32,
                    ..Default::default()
                };
                let mut ok = Thread32First(snapshot.0, &mut entry);
                while ok != 0 {
                    if entry.th32OwnerProcessID == key.pid {
                        let t = Handle::new(OpenThread(
                            THREAD_SUSPEND_RESUME
                                | THREAD_QUERY_LIMITED_INFORMATION
                                | THREAD_SYNCHRONIZE,
                            0,
                            entry.th32ThreadID,
                        ))?;
                        ensure!(
                            GetProcessIdOfThread(t.0) == key.pid,
                            tr::thread_owner_changed()
                        );
                        if SuspendThread(t.0) == u32::MAX {
                            return Err(io::Error::last_os_error().into());
                        }
                        held.push(Suspended(t));
                    }
                    ok = Thread32Next(snapshot.0, &mut entry);
                }
            }
            ensure!(!held.is_empty(), tr::no_threads());
            paused.insert(key, held);
        }
    }
    Ok(())
}
