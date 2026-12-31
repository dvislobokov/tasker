use super::{Location, Scope, StartupTarget, stale, verify};
use crate::data::{Startup, StartupInventory};
use crate::i18n::text as tr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::{
    System::Com::CoTaskMemFree,
    UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup, SHGetKnownFolderPath},
};
use winreg::{RegKey, RegValue, enums::*, transaction::Transaction};

pub(super) const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
const ONCE_DISABLED: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce\AutorunsDisabled";
const POLICY: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

impl Scope {
    fn hive(self) -> RegKey {
        RegKey::predef(if self == Self::User {
            HKEY_CURRENT_USER
        } else {
            HKEY_LOCAL_MACHINE
        })
    }

    fn view(self) -> u32 {
        if self == Self::Machine32 {
            KEY_WOW64_32KEY
        } else {
            KEY_WOW64_64KEY
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::User => tr::user(),
            Self::Machine => tr::computer(),
            Self::Machine32 => tr::computer_32(),
        }
    }

    fn folder_label(self) -> &'static str {
        if self == Self::User {
            tr::user_folder()
        } else {
            tr::shared_folder()
        }
    }
}

fn group(location: Location) -> io::Result<&'static str> {
    match location {
        Location::Run(Scope::Machine32) => Ok("Run32"),
        Location::Run(_) => Ok("Run"),
        Location::Folder(Scope::User | Scope::Machine) => Ok("StartupFolder"),
        _ => Err(stale()),
    }
}

// Explorer stores a little-endian DWORD and a FILETIME. Keep the 6/7
// family distinct from 2/3 so a disable / enable round trip preserves it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Approval {
    Missing,
    Known([u8; 12]),
    Unknown,
}

impl Approval {
    fn read(value: io::Result<RegValue<'_>>) -> Self {
        match value {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::Missing,
            Ok(raw) if raw.vtype == REG_BINARY => match <[u8; 12]>::try_from(raw.bytes.as_ref()) {
                Ok(bytes @ [2 | 3 | 6 | 7, 0, 0, 0, ..]) => Self::Known(bytes),
                _ => Self::Unknown,
            },
            _ => Self::Unknown,
        }
    }

    fn bytes(&self) -> &[u8] {
        match self {
            Self::Known(bytes) => bytes,
            Self::Missing => &[],
            Self::Unknown => &[0xff],
        }
    }

    fn enabled(self) -> bool {
        !matches!(self, Self::Known([3 | 7, ..]))
    }

    fn updated(self, on: bool, now: SystemTime) -> io::Result<[u8; 12]> {
        let base = match self {
            Self::Known([6 | 7, ..]) => 6,
            Self::Known(_) | Self::Missing => 2,
            Self::Unknown => return Err(stale()),
        };
        let mut bytes = [0; 12];
        bytes[0] = base + u8::from(!on);
        if !on {
            let elapsed = now.duration_since(UNIX_EPOCH).map_err(io::Error::other)?;
            let ticks = (elapsed.as_nanos() / 100) as u64 + 116_444_736_000_000_000;
            bytes[4..].copy_from_slice(&ticks.to_le_bytes());
        }
        Ok(bytes)
    }
}

fn read_approval(hive: &RegKey, location: Location, name: &str) -> io::Result<Approval> {
    let path = format!(r"{APPROVED}\{}", group(location)?);
    let value = hive
        .open_subkey_with_flags(path, KEY_QUERY_VALUE | KEY_WOW64_64KEY)
        .and_then(|key| key.get_raw_value(name));
    Ok(Approval::read(value))
}

fn set_approval(hive: &RegKey, item: &Startup, previous: Approval, on: bool) -> io::Result<()> {
    let path = format!(r"{APPROVED}\{}", group(item.target.location)?);
    let flags = KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY;
    let key = match hive.open_subkey_with_flags(&path, flags) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            hive.create_subkey_with_flags(path, flags)?.0
        }
        other => other?,
    };
    if Approval::read(key.get_raw_value(&item.key)) != previous {
        return Err(stale());
    }
    let bytes = previous.updated(on, SystemTime::now())?;
    key.set_raw_value(
        &item.key,
        &RegValue {
            bytes: bytes.as_slice().into(),
            vtype: REG_BINARY,
        },
    )?;
    verify(Approval::read(key.get_raw_value(&item.key)) == Approval::Known(bytes))
}

// Registry value names often contain an opaque profile identifier. Keep that
// identifier in the key, but present a recognizable executable in the table.
pub(super) fn command_path(command: &str) -> &str {
    let command = command.trim_start();
    if let Some(rest) = command.strip_prefix('"') {
        rest.split_once('"').map_or(rest, |(path, _)| path)
    } else {
        command
            .to_ascii_lowercase()
            .find(".exe")
            .map_or(command, |end| &command[..end + 4])
    }
}

fn title(value_name: &str, command: &str) -> String {
    let path = command_path(command);
    let file = path.rsplit(['\\', '/']).next().unwrap_or_default();
    if let Some((name, _)) = crate::monitor::app_identity(path) {
        return name.to_owned();
    }
    match file.to_ascii_lowercase().as_str() {
        "securityhealthsystray.exe" => tr::windows_security().into(),
        "onedrivesetup.exe" => tr::install_onedrive().into(),
        _ => value_name.to_owned(),
    }
}

fn registration(
    location: Location,
    name: String,
    value: &RegValue<'_>,
    approval: Approval,
    active: bool,
) -> Startup {
    let source = match location {
        Location::Run(scope) => scope.label().to_owned(),
        Location::Once(scope) => format!("RunOnce · {}", scope.label()),
        Location::Policy(scope) => format!("{} · {}", tr::startup_policy(), scope.label()),
        _ => unreachable!(),
    };
    let is_string = matches!(value.vtype, REG_SZ | REG_EXPAND_SZ);
    let command = if is_string {
        value.to_string()
    } else {
        format!("{:?}", value.vtype)
    };
    let label = if name.is_empty() { "(Default)" } else { &name };
    let enabled = active && approval.enabled();
    let target = StartupTarget::new(
        location,
        &name,
        &[
            format!("{:?}", value.vtype).as_bytes(),
            value.bytes.as_ref(),
            approval.bytes(),
            &[u8::from(active)],
        ],
    );
    Startup {
        name: title(label, &command),
        icon_path: None,
        missing_file: false,
        source,
        key: name,
        command,
        enabled,
        editable: is_string && !target.managed && approval != Approval::Unknown,
        target,
    }
}

pub(super) fn user_registration(hive: &RegKey, name: &str) -> io::Result<Option<Startup>> {
    let value = hive
        .open_subkey_with_flags(RUN, KEY_QUERY_VALUE | KEY_WOW64_64KEY)
        .and_then(|key| key.get_raw_value(name));
    let value = match value {
        Ok(value) => value,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let location = Location::Run(Scope::User);
    let approval = read_approval(hive, location, name)?;
    Ok(Some(registration(
        location,
        name.to_owned(),
        &value,
        approval,
        true,
    )))
}

fn registry_rows(
    list: &mut StartupInventory,
    hive: &RegKey,
    scope: Scope,
    location: Location,
    path: &str,
) -> io::Result<()> {
    let key = hive.open_subkey_with_flags(path, KEY_QUERY_VALUE | scope.view())?;
    for entry in key.enum_values() {
        let Ok((name, value)) = entry else {
            list.warn(scope.label());
            continue;
        };
        let approval = if matches!(location, Location::Run(_)) {
            read_approval(hive, location, &name)?
        } else {
            Approval::Missing
        };
        list.entries.push(registration(
            location,
            name,
            &value,
            approval,
            path != ONCE_DISABLED,
        ));
    }
    Ok(())
}

fn startup_folder(scope: Scope) -> io::Result<PathBuf> {
    let id = if scope == Scope::User {
        FOLDERID_Startup
    } else {
        FOLDERID_CommonStartup
    };
    let mut raw = std::ptr::null_mut();
    // Respect redirected folders, including those located outside APPDATA.
    unsafe {
        let hr = SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut raw);
        if hr < 0 || raw.is_null() {
            CoTaskMemFree(raw.cast());
            return Err(io::Error::from_raw_os_error(hr));
        }
        use std::os::windows::ffi::OsStringExt;
        let path = std::ffi::OsString::from_wide(windows::core::PWSTR(raw).as_wide());
        CoTaskMemFree(raw.cast());
        Ok(PathBuf::from(path))
    }
}

fn folder_entry(hive: &RegKey, scope: Scope, path: &Path) -> io::Result<(Startup, Approval)> {
    let file = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(stale)?;
    let metadata = path.symlink_metadata()?;
    if metadata.is_dir() || file.eq_ignore_ascii_case("desktop.ini") {
        return Err(stale());
    }
    let location = Location::Folder(scope);
    let approval = read_approval(hive, location, file)?;
    let command = path.to_string_lossy().into_owned();
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let target = StartupTarget::new(
        location,
        file,
        &[
            command.as_bytes(),
            &metadata.len().to_le_bytes(),
            &modified.as_nanos().to_le_bytes(),
            approval.bytes(),
        ],
    );
    Ok((
        Startup {
            name: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            source: scope.folder_label().into(),
            icon_path: None,
            missing_file: false,
            key: file.to_owned(),
            command,
            enabled: approval.enabled(),
            editable: approval != Approval::Unknown,
            target,
        },
        approval,
    ))
}

fn folder_rows(list: &mut StartupInventory, scope: Scope) -> io::Result<()> {
    let hive = scope.hive();
    for entry in std::fs::read_dir(startup_folder(scope)?)? {
        let Ok(entry) = entry else {
            list.warn(scope.folder_label());
            continue;
        };
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case("desktop.ini")
            || entry.file_type().is_ok_and(|t| t.is_dir())
        {
            continue;
        }
        match folder_entry(&hive, scope, &entry.path()) {
            Ok((row, _)) => list.entries.push(row),
            Err(_) => list.warn(scope.folder_label()),
        }
    }
    Ok(())
}

pub(super) fn collect(list: &mut StartupInventory, machine_only: bool) {
    for scope in [Scope::User, Scope::Machine, Scope::Machine32] {
        if machine_only && scope == Scope::User {
            continue;
        }
        let hive = scope.hive();
        for (location, path) in [
            (Location::Run(scope), RUN),
            (Location::Once(scope), ONCE),
            (Location::Once(scope), ONCE_DISABLED),
            (Location::Policy(scope), POLICY),
        ] {
            if let Err(e) = registry_rows(list, &hive, scope, location, path)
                && e.kind() != io::ErrorKind::NotFound
            {
                list.warn(scope.label());
            }
        }
        if scope != Scope::Machine32
            && let Err(e) = folder_rows(list, scope)
            && e.kind() != io::ErrorKind::NotFound
        {
            list.warn(scope.folder_label());
        }
    }
}

// RunOnce has no Explorer approval. Move its exact value transactionally so
// a crash, denied write or duplicate destination cannot lose a setup command.
fn set_once(hive: &RegKey, scope: Scope, item: &Startup, on: bool) -> io::Result<()> {
    let transaction = Transaction::new()?;
    let flags = KEY_QUERY_VALUE | KEY_SET_VALUE | scope.view();
    let (from, to) = if on {
        (ONCE_DISABLED, ONCE)
    } else {
        (ONCE, ONCE_DISABLED)
    };
    let original = {
        let source = hive.open_subkey_transacted_with_flags(from, &transaction, flags)?;
        let value = source.get_raw_value(&item.key)?;
        let current = registration(
            Location::Once(scope),
            item.key.clone(),
            &value,
            Approval::Missing,
            !on,
        );
        if current.target != item.target || !current.editable {
            return Err(stale());
        }
        let (dest, _) = hive.create_subkey_transacted_with_flags(to, &transaction, flags)?;
        match dest.get_raw_value(&item.key) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
            Ok(_) => return Err(stale()),
        }
        dest.set_raw_value(&item.key, &value)?;
        source.delete_value(&item.key)?;
        value
    };
    transaction.commit()?;
    let read = |path| {
        hive.open_subkey_with_flags(path, KEY_QUERY_VALUE | scope.view())?
            .get_raw_value(&item.key)
    };
    verify(read(to)? == original && read(from).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
}

pub(super) fn set_in(hive: &RegKey, item: &Startup, on: bool) -> io::Result<()> {
    let (current, approval) = match item.target.location {
        Location::Once(scope) => return set_once(hive, scope, item, on),
        Location::Run(scope) => {
            let key = hive.open_subkey_with_flags(RUN, KEY_QUERY_VALUE | scope.view())?;
            let value = key.get_raw_value(&item.key)?;
            let approval = read_approval(hive, item.target.location, &item.key)?;
            (
                registration(
                    item.target.location,
                    item.key.clone(),
                    &value,
                    approval,
                    true,
                ),
                approval,
            )
        }
        Location::Folder(scope) => {
            if item.key.contains(['\\', '/', ':']) || matches!(item.key.as_str(), "." | "..") {
                return Err(stale());
            }
            folder_entry(hive, scope, &startup_folder(scope)?.join(&item.key))?
        }
        _ => return Err(stale()),
    };
    if current.target != item.target || !current.editable || current.enabled == on {
        return Err(stale());
    }
    set_approval(hive, &current, approval, on)
}

pub(super) fn set(item: &Startup, on: bool) -> io::Result<()> {
    let scope = match item.target.location {
        Location::Run(scope) | Location::Folder(scope) | Location::Once(scope) => scope,
        _ => return Err(stale()),
    };
    set_in(&scope.hive(), item, on)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_name_is_not_treated_as_an_executable() {
        assert_eq!(
            title(
                "GoogleChromeAutoLaunch_123",
                r#""C:\Program Files\Chrome\chrome.exe" --flag"#
            ),
            "Google Chrome"
        );
        assert_eq!(title("My app", r#"C:\Apps\new-tool.exe -x"#), "My app");
        assert_eq!(
            title("GoogleChromeAutoLaunch_456", r#""C:\Yandex\browser.exe""#),
            tr::yandex_browser()
        );
    }

    use winreg::types::ToRegValue;

    #[test]
    fn recognized_flags_preserve_family_and_disable_timestamp() {
        for base in [2, 6] {
            let mut raw = [0; 12];
            raw[0] = base;
            let original = Approval::Known(raw);
            let disabled = original.updated(false, UNIX_EPOCH).unwrap();
            assert_eq!(disabled[0], base + 1);
            assert_eq!(&disabled[4..], &116_444_736_000_000_000_u64.to_le_bytes());
            assert!(!Approval::Known(disabled).enabled());
            assert_eq!(
                Approval::Known(disabled).updated(true, UNIX_EPOCH).unwrap(),
                raw
            );
        }
        assert_eq!(Approval::Missing.updated(false, UNIX_EPOCH).unwrap()[0], 3);
    }

    #[test]
    fn malformed_or_inaccessible_values_are_never_overwritten() {
        for bytes in [&[6; 12][..], &[3; 1], &[0; 12], &[2, 0, 0, 0, 0]] {
            let value = RegValue {
                bytes: bytes.into(),
                vtype: REG_BINARY,
            };
            assert_eq!(Approval::read(Ok(value)), Approval::Unknown);
        }
        assert_eq!(Approval::read(Ok("test".to_reg_value())), Approval::Unknown);
        assert_eq!(
            Approval::read(Err(io::ErrorKind::PermissionDenied.into())),
            Approval::Unknown
        );
        assert_eq!(
            Approval::read(Err(io::ErrorKind::NotFound.into())),
            Approval::Missing
        );
        assert!(Approval::Unknown.updated(false, UNIX_EPOCH).is_err());
    }

    use super::super::tests::Sandbox;

    #[test]
    fn java_and_lightshot_switch_only_the_right_approval_and_keep_the_command() {
        let (_sandbox, hive) = Sandbox::create();
        for (scope, name, exe, group_name, code) in [
            (
                Scope::Machine32,
                "SunJavaUpdateSched",
                "jusched.exe",
                "Run32",
                6,
            ),
            (Scope::Machine, "Lightshot", "Lightshot.exe", "Run", 2),
            (Scope::User, "Lightshot", "Lightshot.exe", "Run", 6),
        ] {
            let location = Location::Run(scope);
            let key = hive
                .create_subkey_with_flags(RUN, KEY_ALL_ACCESS | scope.view())
                .unwrap()
                .0;
            let command = format!(r#""C:\Program Files (x86)\{exe}" --startup"#);
            let mut value = command.to_reg_value();
            value.vtype = REG_EXPAND_SZ;
            key.set_raw_value(name, &value).unwrap();
            let approvals = hive
                .create_subkey(format!(r"{APPROVED}\{group_name}"))
                .unwrap()
                .0;
            let mut bytes = vec![0u8; 12];
            bytes[0] = code;
            approvals
                .set_raw_value(
                    name,
                    &RegValue {
                        bytes: bytes.into(),
                        vtype: REG_BINARY,
                    },
                )
                .unwrap();
            let row = || {
                registration(
                    location,
                    name.into(),
                    &value,
                    read_approval(&hive, location, name).unwrap(),
                    true,
                )
            };
            let initial = row();
            assert!(initial.editable && initial.enabled);
            set_in(&hive, &initial, false).unwrap();
            assert_eq!(approvals.get_raw_value(name).unwrap().bytes[0], code + 1);
            assert!(!row().enabled);
            assert!(set_in(&hive, &initial, false).is_err());
            set_in(&hive, &row(), true).unwrap();
            assert!(key.get_raw_value(name).unwrap() == value);
            assert!(row().enabled);
            key.set_value(name, &"a replacement").unwrap();
            assert!(set_in(&hive, &initial, false).is_err());
            assert_eq!(approvals.get_raw_value(name).unwrap().bytes[0], code);
        }
    }

    #[test]
    fn common_lightshot_shortcut_is_reversible_without_moving_the_file() {
        let (_sandbox, hive) = Sandbox::create();
        let dir = std::env::temp_dir().join(format!("Tasker-shortcut-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("Lightshot.lnk");
        std::fs::write(&file, b"test").unwrap();
        let row = || folder_entry(&hive, Scope::Machine, &file).unwrap();
        let (before, previous) = row();
        assert!(before.may_require_admin());
        set_approval(&hive, &before, previous, false).unwrap();
        let (off, previous) = row();
        assert!(!off.enabled && off.editable);
        set_approval(&hive, &off, previous, true).unwrap();
        assert!(row().0.enabled);
        assert_eq!(std::fs::read(&file).unwrap(), b"test");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn run_once_preserves_the_original_value_and_rejects_replacements() {
        let (_sandbox, hive) = Sandbox::create();
        let source = hive.create_subkey(ONCE).unwrap().0;
        let key = "!Setup";
        let value = "fixture".to_reg_value();
        source.set_raw_value(key, &value).unwrap();
        let row = |active| {
            registration(
                Location::Once(Scope::User),
                key.into(),
                &value,
                Approval::Missing,
                active,
            )
        };
        set_in(&hive, &row(true), false).unwrap();
        assert!(source.get_raw_value(key).is_err());
        source.set_value(key, &"new").unwrap();
        assert!(set_in(&hive, &row(false), true).is_err());
        assert_eq!(source.get_value::<String, _>(key).unwrap(), "new");
        source.delete_value(key).unwrap();
        set_in(&hive, &row(false), true).unwrap();
        assert!(source.get_raw_value(key).unwrap() == value);
        let policy = registration(
            Location::Policy(Scope::User),
            key.into(),
            &value,
            Approval::Missing,
            true,
        );
        assert!(!policy.editable);
        assert!(set_in(&hive, &policy, false).is_err());
    }
}
