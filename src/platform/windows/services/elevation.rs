//! Single-use UAC helper. No shell, service command lines or general-purpose launch mode.
use super::{control, open_for_action, valid_service};
use crate::data::ServiceAction;
use crate::platform::service_verb;
use crate::platform::windows::{Handle, wide};
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_ELEVATION_REQUIRED, ERROR_GEN_FAILURE, ERROR_INVALID_PARAMETER,
        ERROR_PRIVILEGE_NOT_HELD, WAIT_OBJECT_0,
    },
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::{
        Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize},
        Threading::{
            GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
        },
    },
    UI::{
        Shell::{
            SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
            ShellExecuteExW,
        },
        WindowsAndMessaging::SW_HIDE,
    },
};

pub const SERVICE_HELPER: &str = "--tasker-service";

pub(in crate::platform::windows) fn access_denied(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error().map(|code| code as u32),
        Some(ERROR_ACCESS_DENIED | ERROR_ELEVATION_REQUIRED | ERROR_PRIVILEGE_NOT_HELD)
    )
}

pub(in crate::platform::windows) fn is_elevated() -> io::Result<bool> {
    let mut raw = null_mut();
    let mut elevation = TOKEN_ELEVATION::default();
    let mut written = 0;
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = Handle::new(raw)?;
        if GetTokenInformation(
            token.0,
            TokenElevation,
            (&raw mut elevation).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut written,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(elevation.TokenIsElevated != 0)
}

fn parse_request(mut args: impl Iterator<Item = OsString>) -> Option<(String, ServiceAction)> {
    let verb = args.next()?;
    let name = args.next()?.into_string().ok()?;
    if args.next().is_some() || !valid_service(&name) {
        return None;
    }
    let action = [
        ServiceAction::Start,
        ServiceAction::Stop,
        ServiceAction::Restart,
        ServiceAction::Automatic(true),
        ServiceAction::Automatic(false),
    ]
    .into_iter()
    .find(|&action| verb == service_verb(action))?;
    Some((name, action))
}

/// Entry point for the child. Validate independently and never initiate another elevation.
pub fn run_service_helper(args: impl Iterator<Item = OsString>) -> i32 {
    let Some((name, action)) = parse_request(args) else {
        return ERROR_INVALID_PARAMETER as i32;
    };
    let result = is_elevated().and_then(|elevated| {
        if !elevated {
            return Err(io::Error::from_raw_os_error(
                ERROR_ELEVATION_REQUIRED as i32,
            ));
        }
        control(&open_for_action(&name, action)?, action)
    });
    match result {
        Ok(()) => 0,
        Err(err) => err.raw_os_error().unwrap_or(ERROR_GEN_FAILURE as i32),
    }
}

pub(super) fn run(name: &str, action: ServiceAction) -> io::Result<()> {
    // valid_service excludes embedded quotes and backslashes, so this is one literal argument.
    let parameters = wide(&format!(
        r#"{SERVICE_HELPER} {} "{name}""#,
        service_verb(action)
    ));
    run_helper(&parameters)
}

pub(in crate::platform::windows) fn run_helper(parameters: &[u16]) -> io::Result<()> {
    let process = launch_helper(parameters)?;
    let mut code = 0;
    unsafe {
        if WaitForSingleObject(process.0, INFINITE) != WAIT_OBJECT_0
            || GetExitCodeProcess(process.0, &mut code) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code as i32));
    }
    Ok(())
}

// The only executable accepted here is the current Tasker binary. Each caller
// constructs a typed request and the child validates it again.
pub(in crate::platform::windows) fn launch_helper(parameters: &[u16]) -> io::Result<Handle> {
    let executable: Vec<u16> = std::env::current_exe()?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let verb = wide("runas");
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ptr(),
        lpFile: executable.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };
    // This runs on the command worker. Keep the shell's COM apartment alive for the call.
    unsafe {
        let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
        let hr = CoInitializeEx(null(), flags);
        if hr < 0 {
            return Err(io::Error::from_raw_os_error(hr));
        }
        let result = if ShellExecuteExW(&mut info) == 0 {
            Err(io::Error::last_os_error())
        } else {
            Handle::new(info.hProcess)
        };
        CoUninitialize();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::super::on_open_failure;
    use super::*;
    use crate::i18n::text as tr;
    use windows_sys::Win32::Foundation::{
        ERROR_CANCELLED, ERROR_SERVICE_DOES_NOT_EXIST, ERROR_TIMEOUT,
    };

    fn error(code: u32) -> io::Error {
        io::Error::from_raw_os_error(code as i32)
    }

    #[test]
    fn only_permission_failures_from_a_normal_token_can_prompt() {
        // Read the real token without requesting any changes to it.
        is_elevated().unwrap();
        for code in [
            ERROR_ACCESS_DENIED,
            ERROR_ELEVATION_REQUIRED,
            ERROR_PRIVILEGE_NOT_HELD,
        ] {
            on_open_failure(error(code), || Ok(false), || Ok(())).unwrap();
            assert!(
                on_open_failure(error(code), || Ok(true), || panic!("duplicate prompt")).is_err()
            );
        }
        for code in [
            ERROR_CANCELLED,
            ERROR_SERVICE_DOES_NOT_EXIST,
            ERROR_INVALID_PARAMETER,
        ] {
            assert!(
                on_open_failure(error(code), || panic!("token query"), || panic!("prompt"))
                    .is_err()
            );
        }
    }

    #[test]
    fn cancellation_and_service_errors_are_reported_to_the_parent() {
        for (code, message) in [
            (ERROR_CANCELLED, tr::authorization_cancelled()),
            (ERROR_TIMEOUT, tr::stop_timeout()),
        ] {
            let err = on_open_failure(
                error(ERROR_ACCESS_DENIED),
                || Ok(false),
                || Err(error(code)),
            )
            .unwrap_err();
            assert_eq!(err.to_string(), message);
        }
        let err = on_open_failure(
            error(ERROR_ACCESS_DENIED),
            || Ok(false),
            || Err(error(ERROR_ACCESS_DENIED)),
        )
        .unwrap_err();
        assert!(access_denied(&err.downcast::<io::Error>().unwrap()));
    }

    #[test]
    fn helper_accepts_only_one_known_action_and_one_valid_service() {
        for action in [
            ServiceAction::Start,
            ServiceAction::Stop,
            ServiceAction::Restart,
            ServiceAction::Automatic(true),
            ServiceAction::Automatic(false),
        ] {
            let name = "Служба разработки & QA";
            let args = [service_verb(action), name].map(OsString::from);
            assert_eq!(parse_request(args.into_iter()), Some((name.into(), action)));
        }
        for args in [
            &["stop"][..],
            &["execute", "example"],
            &["stop", "example", "other"],
            &["stop", "RpcSs"],
            &["disable", "WinDefend"],
            &["stop", ""],
            &["stop", "a\" b"],
            &["start", "a\\b"],
            &["restart", "a/b"],
            &["stop", "a\0b"],
        ] {
            assert_eq!(parse_request(args.iter().map(OsString::from)), None);
        }
        assert!(!valid_service(&"a".repeat(257)));
    }
}
