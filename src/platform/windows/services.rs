use super::wide;
use crate::data::{Service, ServiceAction, ServiceState};
use crate::i18n::text as tr;
use crate::platform::protect_service;
use anyhow::{Context, Result, bail, ensure};
use std::io;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{ERROR_CANCELLED, ERROR_MORE_DATA, ERROR_TIMEOUT},
    System::Services::*,
};

pub(super) mod elevation;
pub use elevation::{SERVICE_HELPER, run_service_helper};

struct Sc(SC_HANDLE);
impl Sc {
    fn new(raw: SC_HANDLE) -> io::Result<Self> {
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Sc(raw))
        }
    }
    fn service(&self, name: &str, rights: u32) -> io::Result<Self> {
        Self::new(unsafe { OpenServiceW(self.0, wide(name).as_ptr(), rights) })
    }
}
impl Drop for Sc {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}

unsafe fn string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SCM owns these NUL-terminated strings inside the caller-supplied buffer.
    unsafe {
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
    }
}
fn state(status: u32) -> ServiceState {
    match status {
        SERVICE_RUNNING => ServiceState::Running,
        SERVICE_STOPPED => ServiceState::Stopped,
        SERVICE_PAUSED => ServiceState::Paused,
        _ => ServiceState::Pending,
    }
}
fn configuration(sc: &Sc, name: &str) -> (Option<bool>, String) {
    let Ok(s) = sc.service(name, SERVICE_QUERY_CONFIG) else {
        return (None, String::new());
    };
    let mut buffer = [0usize; 8192 / size_of::<usize>()];
    let len = std::mem::size_of_val(&buffer) as u32;
    let mut needed = 0;
    unsafe {
        let ptr = buffer.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
        let automatic = if QueryServiceConfigW(s.0, ptr, len, &mut needed) != 0 {
            match (*ptr).dwStartType {
                SERVICE_AUTO_START => Some(true),
                SERVICE_DEMAND_START => Some(false),
                _ => None,
            }
        } else {
            None
        };
        let desc = if QueryServiceConfig2W(
            s.0,
            SERVICE_CONFIG_DESCRIPTION,
            buffer.as_mut_ptr().cast(),
            len,
            &mut needed,
        ) != 0
        {
            let item = &*buffer.as_ptr().cast::<SERVICE_DESCRIPTIONW>();
            string(item.lpDescription)
        } else {
            String::new()
        };
        (automatic, desc)
    }
}

pub fn services() -> Result<Vec<Service>> {
    let sc = Sc::new(unsafe {
        OpenSCManagerW(
            null(),
            null(),
            SC_MANAGER_ENUMERATE_SERVICE | SC_MANAGER_CONNECT,
        )
    })?;
    let mut list = Vec::new();
    let mut buffer = vec![0usize; 256 * 1024 / size_of::<usize>()];
    let mut resume = 0;
    loop {
        let (mut needed, mut count) = (0, 0);
        let done = unsafe {
            EnumServicesStatusExW(
                sc.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buffer.as_mut_ptr().cast(),
                (buffer.len() * size_of::<usize>()) as u32,
                &mut needed,
                &mut count,
                &mut resume,
                null(),
            )
        } != 0;
        if !done {
            let err = io::Error::last_os_error();
            if err.raw_os_error() != Some(ERROR_MORE_DATA as i32) || count == 0 {
                return Err(err.into());
            }
        }
        // The aligned allocation stays alive and unchanged through the entire iteration.
        let rows = unsafe {
            std::slice::from_raw_parts(
                buffer.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            )
        };
        for entry in rows {
            let name = unsafe { string(entry.lpServiceName) };
            let title = unsafe { string(entry.lpDisplayName) };
            let status = &entry.ServiceStatusProcess;
            let (automatic, description) = configuration(&sc, &name);
            list.push(Service {
                protected: protect_service(&name),
                name,
                title,
                description,
                state: state(status.dwCurrentState),
                pid: (status.dwProcessId != 0).then_some(status.dwProcessId),
                automatic,
            });
        }
        if done {
            break;
        }
    }
    Ok(list)
}

pub fn service_action(name: &str, action: ServiceAction) -> Result<()> {
    ensure!(valid_service(name), tr::system_service_denied());
    // Acquire every right up front. Never replay a restart that already sent STOP.
    match open_for_action(name, action) {
        Ok(service) => service_result(control(&service, action)),
        Err(err) => on_open_failure(err, elevation::is_elevated, || elevation::run(name, action)),
    }
}

fn on_open_failure(
    err: io::Error,
    is_elevated: impl FnOnce() -> io::Result<bool>,
    prompt: impl FnOnce() -> io::Result<()>,
) -> Result<()> {
    if elevation::access_denied(&err) && !is_elevated()? {
        service_result(prompt())
    } else {
        Err(err).context(tr::service_open_failed())
    }
}

fn service_result(result: io::Result<()>) -> Result<()> {
    match result {
        Err(err) if err.raw_os_error() == Some(ERROR_CANCELLED as i32) => {
            bail!(tr::authorization_cancelled())
        }
        Err(err) if err.raw_os_error() == Some(ERROR_TIMEOUT as i32) => bail!(tr::stop_timeout()),
        other => Ok(other?),
    }
}

fn valid_service(name: &str) -> bool {
    !name.trim().is_empty()
        && !protect_service(name.trim())
        && !name.contains(['\\', '/', '"'])
        && !name.chars().any(char::is_control)
        && name.encode_utf16().count() <= 256
}

fn open_for_action(name: &str, action: ServiceAction) -> io::Result<Sc> {
    let sc = Sc::new(unsafe { OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT) })?;
    let access = match action {
        ServiceAction::Start => SERVICE_START,
        ServiceAction::Stop => SERVICE_STOP,
        ServiceAction::Restart => SERVICE_STOP | SERVICE_START | SERVICE_QUERY_STATUS,
        ServiceAction::Automatic(_) => SERVICE_CHANGE_CONFIG,
    };
    sc.service(name, access)
}

fn control(s: &Sc, action: ServiceAction) -> io::Result<()> {
    let check = |ok: i32| -> io::Result<()> {
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    };
    unsafe {
        if let ServiceAction::Automatic(enable) = action {
            let mode = if enable {
                SERVICE_AUTO_START
            } else {
                SERVICE_DEMAND_START
            };
            return check(ChangeServiceConfigW(
                s.0,
                SERVICE_NO_CHANGE,
                mode,
                SERVICE_NO_CHANGE,
                null(),
                null(),
                null_mut(),
                null(),
                null(),
                null(),
                null(),
            ));
        }
        if matches!(action, ServiceAction::Stop | ServiceAction::Restart) {
            let mut status = SERVICE_STATUS::default();
            check(ControlService(s.0, SERVICE_CONTROL_STOP, &mut status))?;
            if action == ServiceAction::Restart {
                let start = Instant::now();
                while status.dwCurrentState != SERVICE_STOPPED {
                    if start.elapsed() > Duration::from_secs(30) {
                        return Err(io::Error::from_raw_os_error(ERROR_TIMEOUT as i32));
                    }
                    std::thread::sleep(Duration::from_millis(200));
                    check(QueryServiceStatus(s.0, &mut status))?;
                }
            }
        }
        if matches!(action, ServiceAction::Start | ServiceAction::Restart) {
            check(StartServiceW(s.0, 0, null()))?;
        }
    }
    Ok(())
}
