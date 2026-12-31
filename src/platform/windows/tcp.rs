//! Optional, session-scoped TCP statistics. The elevated process has no IPC
//! command interface: it can only enable counters and wait for its owner to exit.
use super::{Handle, services::elevation, wide};
use crate::{i18n::text as tr, traffic::windows::Source};
use anyhow::{Result, bail};
use netstat2::{AddressFamilyFlags, ProtocolFlags, get_sockets_info};
use std::ffi::OsString;
use std::io;
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_CANCELLED, ERROR_GEN_FAILURE,
        ERROR_INVALID_PARAMETER, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    System::Threading::*,
};

pub const TCP_HELPER: &str = "--tasker-tcp";

pub struct TcpSession {
    stop: Handle,
    helper: Handle,
}

fn stop_name(pid: u32) -> Vec<u16> {
    wide(&format!(r"Local\Tasker-TCP-Stop-{pid}"))
}

impl TcpSession {
    pub fn start() -> Result<Self> {
        let pid = std::process::id();
        // SAFETY: null security attributes select the user's default DACL.
        let stop = unsafe {
            let name = stop_name(pid);
            let stop = Handle::new(CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()))?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                bail!(tr::wait_previous());
            }
            stop
        };
        let helper = match elevation::launch_helper(&wide(&format!("{TCP_HELPER} {pid}"))) {
            Err(error) if error.raw_os_error() == Some(ERROR_CANCELLED as i32) => {
                bail!(tr::authorization_cancelled())
            }
            result => result?,
        };
        Ok(Self { stop, helper })
    }

    pub fn active(&self) -> bool {
        // SAFETY: the session owns the process handle and does not block the UI.
        unsafe { WaitForSingleObject(self.helper.0, 0) == WAIT_TIMEOUT }
    }
}

impl Drop for TcpSession {
    fn drop(&mut self) {
        // SAFETY: the event remains open until both owners release it.
        unsafe {
            SetEvent(self.stop.0);
        }
    }
}

fn executable(handle: HANDLE) -> io::Result<Vec<u16>> {
    let mut name = vec![0u16; 32768];
    let mut len = name.len() as u32;
    // SAFETY: len is supplied in UTF-16 code units.
    if unsafe { QueryFullProcessImageNameW(handle, 0, name.as_mut_ptr(), &mut len) } == 0 {
        return Err(io::Error::last_os_error());
    }
    name.truncate(len as usize);
    Ok(name)
}

fn collect(pid: u32) -> io::Result<()> {
    if !elevation::is_elevated()? || pid == std::process::id() {
        return Err(io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32));
    }
    // SAFETY: both returned handles are owned. Only query/wait access is
    // requested. The helper is tied to a live instance of the same executable.
    let (parent, stop) = unsafe {
        let parent = Handle::new(OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        ))?;
        if executable(parent.0)? != executable(GetCurrentProcess())? {
            return Err(io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32));
        }
        let stop = Handle::new(OpenEventW(
            SYNCHRONIZATION_SYNCHRONIZE,
            0,
            stop_name(pid).as_ptr(),
        ))?;
        (parent, stop)
    };
    let handles = [parent.0, stop.0];
    let mut reader = Source::default();
    let mut delay = 0;
    loop {
        // SAFETY: both handles remain valid for the entire wait.
        match unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, delay) } {
            WAIT_TIMEOUT => {}
            code if code == WAIT_OBJECT_0 || code == WAIT_OBJECT_0 + 1 => break,
            _ => return Err(io::Error::last_os_error()),
        }
        if let Ok(rows) = get_sockets_info(
            AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
            ProtocolFlags::TCP,
        ) {
            reader.enable_current(&rows);
        }
        delay = 2000;
    }
    Ok(())
}

pub fn run_tcp_helper(mut args: impl Iterator<Item = OsString>) -> i32 {
    let Some(pid) = args
        .next()
        .and_then(|v| v.into_string().ok()?.parse::<u32>().ok())
        .filter(|&v| v > 4 && args.next().is_none())
    else {
        return ERROR_INVALID_PARAMETER as i32;
    };
    match collect(pid) {
        Ok(()) => 0,
        Err(e) => e.raw_os_error().unwrap_or(ERROR_GEN_FAILURE as i32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_or_extra_arguments_before_opening_handles() {
        for args in [
            vec![],
            vec!["0"],
            vec!["-1"],
            vec!["123", "start"],
            vec!["shell"],
        ] {
            assert_eq!(
                run_tcp_helper(args.into_iter().map(OsString::from)),
                ERROR_INVALID_PARAMETER as i32
            );
        }
    }
}
