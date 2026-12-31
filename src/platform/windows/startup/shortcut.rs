//! Opt-in Windows shortcut. The visible notification-area host is this same
//! executable in a separate mode, with no GPUI window or monitoring workers.
mod host;
mod input;

use super::{Location, Scope, registry};
use crate::data::Startup;
use crate::i18n::text as tr;
use anyhow::{Context, Result, bail, ensure};
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use winreg::{RegKey, enums::*};

pub const HOST: &str = "--tasker-shortcut";
pub const REMOVE: &str = "--remove-tasker-shortcut";
const NAME: &str = "Tasker (Ctrl+Shift+Esc)";

fn command(exe: &Path) -> Result<String> {
    let path = exe.to_str().context(tr::shortcut_path())?;
    ensure!(
        exe.is_absolute() && !path.contains(['"', '\0']),
        tr::shortcut_path()
    );
    let command = format!(r#""{path}" {HOST}"#);
    ensure!(command.encode_utf16().count() < 260, tr::shortcut_path());
    Ok(command)
}

fn user() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}

fn matches_exe(entry: &Startup, command: &str) -> bool {
    entry.target.location == Location::Run(Scope::User)
        && entry.key == NAME
        && entry.command.eq_ignore_ascii_case(command)
}

fn registered(hive: &RegKey, command: &str) -> Result<bool> {
    Ok(registry::user_registration(hive, NAME)?
        .is_some_and(|entry| matches_exe(&entry, command) && entry.enabled && entry.editable))
}

fn remove(hive: &RegKey, command: &str) -> Result<()> {
    // An uninstaller from an older copy must never remove another copy's setting.
    let Some(entry) = registry::user_registration(hive, NAME)? else {
        return Ok(());
    };
    if matches_exe(&entry, command) {
        let run = hive.open_subkey_with_flags(
            registry::RUN,
            KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY,
        )?;
        let value = run.get_value::<String, _>(NAME)?;
        if value.eq_ignore_ascii_case(command) {
            run.delete_value(NAME)?;
        }
    }
    Ok(())
}

fn install(hive: &RegKey, command: &str, start: impl FnOnce() -> Result<()>) -> Result<()> {
    let previous = registry::user_registration(hive, NAME)?;
    if let Some(old) = &previous {
        ensure!(matches_exe(old, command), tr::shortcut_conflict());
    } else {
        let (key, _) = hive.create_subkey_with_flags(
            registry::RUN,
            KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY,
        )?;
        match key.get_raw_value(NAME) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => key.set_value(NAME, &command)?,
            Err(err) => return Err(err.into()),
            Ok(_) => bail!(tr::shortcut_conflict()),
        }
    }
    let result = (|| {
        let entry =
            registry::user_registration(hive, NAME)?.context(tr::startup_changed_refresh())?;
        ensure!(
            matches_exe(&entry, command) && entry.editable,
            tr::entry_protected()
        );
        if !entry.enabled {
            registry::set_in(hive, &entry, true)?;
        }
        start()
    })();
    if result.is_err() {
        if previous.is_none() {
            remove(hive, command)?;
        } else if previous.is_some_and(|old| !old.enabled)
            && let Some(entry) = registry::user_registration(hive, NAME)?
            && matches_exe(&entry, command)
            && entry.enabled
        {
            registry::set_in(hive, &entry, false)?;
        }
    }
    result
}

fn start_host() -> Result<()> {
    if host::running() {
        return Ok(());
    }
    let mut child = Command::new(std::env::current_exe()?).arg(HOST).spawn()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if host::running() {
            return Ok(());
        }
        if child.try_wait()?.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    bail!(tr::shortcut_failed())
}

pub fn active() -> bool {
    host::running()
}

pub fn configure(on: bool) -> Result<()> {
    if !on {
        return uninstall();
    }
    let command = command(&std::env::current_exe()?)?;
    install(&user(), &command, start_host)
}

pub fn uninstall() -> Result<()> {
    let path = std::env::current_exe()?;
    if let Ok(command) = command(&path) {
        remove(&user(), &command)?;
    }
    host::stop()
}

/// Keep the Settings switch and the regular Windows Startup tab in agreement.
pub fn sync() -> Result<()> {
    let Ok(command) = command(&std::env::current_exe()?) else {
        return Ok(());
    };
    if registered(&user(), &command)? {
        start_host()
    } else {
        host::stop()
    }
}

pub fn owns(item: &Startup) -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| command(&path).ok())
        .is_some_and(|cmd| matches_exe(item, &cmd))
}

pub fn run() -> Result<()> {
    let exe = std::env::current_exe()?;
    if registered(&user(), &command(&exe)?)? {
        host::run()
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Sandbox;
    use super::*;

    #[test]
    fn registration_is_opt_in_reversible_and_owned_by_one_copy() {
        let (_sandbox, hive) = Sandbox::create();
        let cmd = command(Path::new(r"C:\Program Files\Задачи\Tasker.exe")).unwrap();
        assert_eq!(
            cmd,
            r#""C:\Program Files\Задачи\Tasker.exe" --tasker-shortcut"#
        );
        let other = command(Path::new(r"D:\Portable\Tasker.exe")).unwrap();
        assert!(!registered(&hive, &cmd).unwrap());
        install(&hive, &cmd, || Ok(())).unwrap();
        assert!(registered(&hive, &cmd).unwrap());
        assert!(install(&hive, &other, || panic!("conflict")).is_err());
        remove(&hive, &other).unwrap();
        assert!(registered(&hive, &cmd).unwrap());
        let item = registry::user_registration(&hive, NAME).unwrap().unwrap();
        registry::set_in(&hive, &item, false).unwrap();
        assert!(!registered(&hive, &cmd).unwrap());
        assert!(install(&hive, &cmd, || bail!("no tray")).is_err());
        assert!(!registered(&hive, &cmd).unwrap());
        install(&hive, &cmd, || Ok(())).unwrap();
        assert!(registered(&hive, &cmd).unwrap());
        remove(&hive, &cmd).unwrap();
        assert!(registry::user_registration(&hive, NAME).unwrap().is_none());
    }

    #[test]
    fn failed_first_start_rolls_back_without_touching_other_values() {
        let (_sandbox, hive) = Sandbox::create();
        let key = hive.create_subkey(registry::RUN).unwrap().0;
        key.set_value("Other", &"fixture").unwrap();
        let cmd = command(Path::new(r"C:\Tasker\Tasker.exe")).unwrap();
        assert!(install(&hive, &cmd, || bail!("no hotkey")).is_err());
        assert!(registry::user_registration(&hive, NAME).unwrap().is_none());
        assert_eq!(key.get_value::<String, _>("Other").unwrap(), "fixture");
        assert!(command(Path::new("Tasker.exe")).is_err());
        assert!(command(Path::new(&format!(r"C:\{}\Tasker.exe", "a".repeat(250)))).is_err());
    }
}
