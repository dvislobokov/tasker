//! Windows logon registrations. The worker enumerates every provider independently.
//! Only a confirmed, unchanged registration may be passed to a writer.
mod metadata;
mod packaged;
mod registry;
mod scheduled;
pub mod shortcut;

use super::{services::elevation, wide};
use crate::data::{Startup, StartupInventory};
use crate::i18n::text as tr;
use anyhow::{Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows_sys::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_ELEVATION_REQUIRED, ERROR_GEN_FAILURE, ERROR_INVALID_PARAMETER,
    ERROR_REVISION_MISMATCH, ERROR_WRITE_FAULT,
};

pub const STARTUP_HELPER: &str = "--tasker-startup";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    User,
    Machine,
    Machine32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Location {
    Run(Scope),
    Folder(Scope),
    Once(Scope),
    Policy(Scope),
    Package(packaged::State),
    Scheduled,
}

impl Location {
    fn machine(self) -> bool {
        match self {
            Self::Run(s) | Self::Folder(s) | Self::Once(s) => s != Scope::User,
            Self::Scheduled => true,
            Self::Policy(_) | Self::Package(_) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StartupTarget {
    location: Location,
    signature: String,
    managed: bool,
}

impl StartupTarget {
    // A snapshot identifier, not an authorization token. Exclude translated labels
    // and never put user commands, arguments or registry paths on the UAC command line.
    fn new(location: Location, key: &str, fields: &[&[u8]]) -> Self {
        let mut hash = Sha256::new();
        hash.update(format!("{location:?}\0"));
        for field in std::iter::once(key.as_bytes()).chain(fields.iter().copied()) {
            hash.update((field.len() as u64).to_le_bytes());
            hash.update(field);
        }
        Self {
            location,
            signature: format!("{:x}", hash.finalize()),
            managed: matches!(location, Location::Policy(_)),
        }
    }
}

impl Startup {
    pub fn scheduled(&self) -> bool {
        self.target.location == Location::Scheduled
    }

    pub fn packaged(&self) -> bool {
        matches!(self.target.location, Location::Package(_))
    }

    pub fn known_state(&self) -> bool {
        self.editable || self.target.managed
    }

    pub fn may_require_admin(&self) -> bool {
        self.editable && self.target.location.machine()
    }

    pub fn startup_note(&self) -> &'static str {
        match self.target.location {
            _ if self.target.managed => tr::startup_managed(),
            _ if !self.editable => tr::startup_unknown(),
            Location::Scheduled => tr::startup_task_warning(),
            Location::Once(_) => tr::startup_once_warning(),
            _ if self.may_require_admin() => tr::startup_admin(),
            _ => "",
        }
    }
}

impl StartupInventory {
    fn warn(&mut self, provider: &str) {
        if !self.unavailable.iter().any(|name| name == provider) {
            self.unavailable.push(provider.into());
        }
    }
}

// Balance WinRT on the worker before calling ShellExecute's STA-only UAC code.
struct Apartment;
impl Apartment {
    fn enter() -> io::Result<Self> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(os_error)?;
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

fn os_error(err: windows::core::Error) -> io::Error {
    let code = err.code().0 as u32;
    if code >> 16 == 0x8007 {
        io::Error::from_raw_os_error((code & 0xffff) as i32)
    } else {
        io::Error::from_raw_os_error(code as i32)
    }
}

fn stale() -> io::Error {
    io::Error::from_raw_os_error(ERROR_REVISION_MISMATCH as i32)
}

fn verify(matches: bool) -> io::Result<()> {
    if matches {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(ERROR_WRITE_FAULT as i32))
    }
}

pub fn startup_inventory() -> StartupInventory {
    let mut list = StartupInventory::default();
    registry::collect(&mut list, false);
    if packaged::collect(&mut list).is_err() {
        list.warn(tr::startup_package());
    }
    // Read names and icons only for display. Elevated helpers never inspect binaries.
    for entry in &mut list.entries {
        metadata::prepare(entry);
    }
    if scheduled::collect(&mut list).is_err() {
        list.warn(tr::startup_scheduler());
    }
    list
}

pub fn startup() -> Result<Vec<Startup>> {
    Ok(startup_inventory().entries)
}

fn write(item: &Startup, on: bool) -> io::Result<()> {
    if !item.editable || item.enabled == on {
        return Err(stale());
    }
    match item.target.location {
        Location::Package(_) => packaged::set(item, on),
        Location::Scheduled => scheduled::set(item, on),
        Location::Policy(_) => Err(stale()),
        _ => registry::set(item, on),
    }
}

fn with_elevation(
    item: &Startup,
    result: io::Result<()>,
    elevated: impl FnOnce() -> io::Result<bool>,
    prompt: impl FnOnce() -> io::Result<()>,
) -> Result<()> {
    let result = match result {
        Err(e) if item.may_require_admin() && elevation::access_denied(&e) && !elevated()? => {
            prompt()
        }
        other => other,
    };
    match result {
        Err(e) if e.raw_os_error() == Some(ERROR_CANCELLED as i32) => {
            bail!(tr::authorization_cancelled())
        }
        Err(e) if e.raw_os_error() == Some(ERROR_REVISION_MISMATCH as i32) => {
            bail!(tr::startup_changed_refresh())
        }
        Err(e) if e.raw_os_error() == Some(ERROR_WRITE_FAULT as i32) => {
            bail!(tr::startup_verify_failed())
        }
        Err(e) if elevation::access_denied(&e) => bail!(tr::startup_denied()),
        other => Ok(other?),
    }
}

pub fn set_startup(item: &Startup, on: bool) -> Result<()> {
    ensure!(
        item.editable && item.enabled != on,
        tr::startup_changed_refresh()
    );
    with_elevation(item, write(item, on), elevation::is_elevated, || {
        let provider = if item.scheduled() { "task" } else { "machine" };
        let action = if on { "enable" } else { "disable" };
        elevation::run_helper(&wide(&format!(
            "{STARTUP_HELPER} {provider} {action} {}",
            item.target.signature
        )))
    })
}

fn parse_request(mut args: impl Iterator<Item = OsString>) -> Option<(bool, bool, String)> {
    let scheduled = match args.next()?.to_str()? {
        "machine" => false,
        "task" => true,
        _ => return None,
    };
    let on = match args.next()?.to_str()? {
        "enable" => true,
        "disable" => false,
        _ => return None,
    };
    let signature = args.next()?.into_string().ok()?;
    (args.next().is_none()
        && signature.len() == 64
        && signature.bytes().all(|b| b.is_ascii_hexdigit()))
    .then_some((scheduled, on, signature))
}

fn matching<'a>(
    list: &'a StartupInventory,
    signature: &str,
    on: bool,
    elevated: bool,
) -> io::Result<&'a Startup> {
    let mut candidates = list.entries.iter().filter(|s| {
        s.editable
            && s.enabled != on
            && s.target.signature == signature
            && (!elevated || s.may_require_admin())
    });
    let item = candidates.next().ok_or_else(stale)?;
    if candidates.next().is_some() {
        return Err(stale());
    }
    Ok(item)
}

/// This child can only switch a machine registration or existing boot/logon
/// task. It cannot run a command, create a scheduled task or write to HKCU.
pub fn run_startup_helper(args: impl Iterator<Item = OsString>) -> i32 {
    let Some((task, on, signature)) = parse_request(args) else {
        return ERROR_INVALID_PARAMETER as i32;
    };
    let result = (|| {
        if !elevation::is_elevated()? {
            return Err(io::Error::from_raw_os_error(
                ERROR_ELEVATION_REQUIRED as i32,
            ));
        }
        let mut list = StartupInventory::default();
        if task {
            scheduled::collect(&mut list)?;
        } else {
            registry::collect(&mut list, true);
        }
        write(matching(&list, &signature, on, true)?, on)
    })();
    match result {
        Ok(()) => 0,
        Err(e) => e.raw_os_error().unwrap_or(ERROR_GEN_FAILURE as i32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, REG_CREATED_NEW_KEY},
    };

    // The test root is an unrelated, unique HKCU subkey. No real startup
    // folder, approval, Run value or installed app is touched by these tests.
    pub(super) struct Sandbox(String);
    impl Sandbox {
        pub(super) fn create() -> (Self, RegKey) {
            let path = format!(
                r"Software\TaskerTest-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            );
            let (hive, disposition) = RegKey::predef(HKEY_CURRENT_USER)
                .create_subkey(&path)
                .unwrap();
            assert_eq!(disposition, REG_CREATED_NEW_KEY);
            (Self(path), hive)
        }
    }
    impl Drop for Sandbox {
        fn drop(&mut self) {
            RegKey::predef(HKEY_CURRENT_USER)
                .delete_subkey_all(&self.0)
                .unwrap();
        }
    }

    fn sample(location: Location) -> Startup {
        Startup {
            name: "Java Updater".into(),
            source: "Computer".into(),
            command: "jusched.exe".into(),
            key: "SunJavaUpdateSched".into(),
            icon_path: None,
            missing_file: false,
            target: StartupTarget::new(location, "SunJavaUpdateSched", &[b"jusched.exe"]),
            enabled: true,
            editable: true,
        }
    }

    #[test]
    fn packaged_tasks_do_not_require_a_standalone_exe() {
        let path = std::env::temp_dir().join(format!("tasker-missing-{}.exe", std::process::id()));
        let mut package = sample(Location::Package(packaged::State::Value(2)));
        package.command = path.to_string_lossy().into_owned();
        metadata::prepare(&mut package);
        assert!(package.packaged() && !package.missing_file && package.editable);
    }

    #[test]
    fn helper_only_accepts_a_known_action_and_digest() {
        let id = "a".repeat(64);
        let parse = |values: &[&str]| parse_request(values.iter().map(OsString::from));
        assert_eq!(
            parse(&["machine", "disable", &id]),
            Some((false, false, id.clone()))
        );
        assert_eq!(
            parse(&["task", "enable", &id]),
            Some((true, true, id.clone()))
        );
        assert!(parse(&["machine", "enable", "test.exe"]).is_none());
        assert!(parse(&["task", "disable", &"x".repeat(64)]).is_none());
        assert!(parse(&["task", "delete", &id]).is_none());
        assert!(parse(&["user", "enable", &id]).is_none());
        assert!(parse(&["task", "disable", &id, "extra"]).is_none());
    }

    #[test]
    fn helper_refuses_changed_duplicate_or_personal_targets() {
        let machine = sample(Location::Run(Scope::Machine32));
        let user = sample(Location::Run(Scope::User));
        let mut list = StartupInventory::default();
        list.entries.push(user.clone());
        list.entries.push(machine.clone());
        let id = &machine.target.signature;
        assert_eq!(matching(&list, id, false, true).unwrap(), &machine);
        assert!(matching(&list, &user.target.signature, false, true).is_err());
        assert!(matching(&list, id, true, true).is_err());
        list.entries.push(machine.clone());
        assert!(matching(&list, id, false, true).is_err());
        list.entries.pop();
        list.entries[1].target =
            StartupTarget::new(machine.target.location, &machine.key, &[b"changed.exe"]);
        assert!(matching(&list, id, false, true).is_err());
    }

    #[test]
    fn only_permission_failures_prompt_once_and_cancellation_is_reported() {
        let denied = || Err(io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32));
        for location in [
            Location::Run(Scope::Machine32),
            Location::Run(Scope::Machine),
            Location::Folder(Scope::Machine),
            Location::Scheduled,
        ] {
            let item = sample(location);
            with_elevation(&item, denied(), || Ok(false), || Ok(())).unwrap();
            assert!(
                with_elevation(&item, denied(), || Ok(true), || panic!("duplicate prompt"))
                    .is_err()
            );
            assert!(with_elevation(&item, Err(stale()), || panic!(), || panic!()).is_err());
            let err = with_elevation(
                &item,
                denied(),
                || Ok(false),
                || Err(io::Error::from_raw_os_error(ERROR_CANCELLED as i32)),
            )
            .unwrap_err();
            assert_eq!(err.to_string(), tr::authorization_cancelled());
        }
        let item = sample(Location::Run(Scope::User));
        assert!(with_elevation(&item, denied(), || panic!(), || panic!()).is_err());
        with_elevation(&item, Ok(()), || panic!(), || panic!()).unwrap();
    }

    #[test]
    #[ignore = "read-only check against this Windows user's startup sources"]
    fn inspect_windows_startup_inventory() {
        let start = std::time::Instant::now();
        let list = startup_inventory();
        let mut sources = std::collections::BTreeMap::new();
        for row in &list.entries {
            let counts = sources
                .entry(format!("{:?}", row.target.location))
                .or_insert([0; 3]);
            counts[0] += 1;
            counts[1] += usize::from(row.enabled);
            counts[2] += usize::from(row.editable);
        }
        println!(
            "total/enabled/editable: {sources:?}, unavailable: {:?}, elapsed {:?}",
            list.unavailable,
            start.elapsed()
        );
        assert!(list.entries.iter().all(|item| !item.name.is_empty()));
    }
}
