//! Packaged startup applications belong to the current user. SystemAppData
//! also contains unrelated data; only registered manifest tasks are eligible.
use super::{Apartment, Location, StartupTarget, matching, os_error, stale, verify};
use crate::data::{Startup, StartupInventory};
use crate::i18n::text as tr;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};
use windows::{ApplicationModel::Package, Management::Deployment::PackageManager, core::HSTRING};
use windows_sys::Win32::UI::Shell::{PathCreateFromUrlW, SHLoadIndirectString};
use winreg::{RegKey, enums::*};

const APP_DATA: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
const POLICIES: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\System";

struct Declaration<'a> {
    id: &'a str,
    name: &'a str,
    exe: &'a str,
    default_on: bool,
    full_trust: bool,
}

fn identifier(value: &str) -> bool {
    !matches!(value, "" | "." | "..") && !value.contains(['\\', '/', '\0'])
}

fn declarations<'a>(doc: &'a roxmltree::Document<'_>) -> impl Iterator<Item = Declaration<'a>> {
    doc.descendants().filter_map(|task| {
        if !task.is_element() || task.tag_name().name() != "StartupTask" {
            return None;
        }
        let extension = task.parent_element()?;
        if extension.tag_name().name() != "Extension"
            || !extension
                .attribute("Category")?
                .eq_ignore_ascii_case("windows.startupTask")
        {
            return None;
        }
        let id = task.attribute("TaskId").filter(|s| identifier(s))?;
        let inherited = |name| {
            extension
                .ancestors()
                .filter(|node| matches!(node.tag_name().name(), "Application" | "Extension"))
                .find_map(|node| node.attribute(name))
        };
        Some(Declaration {
            id,
            name: task.attribute("DisplayName").unwrap_or_default(),
            exe: inherited("Executable").unwrap_or_default(),
            default_on: matches!(task.attribute("Enabled"), Some("true" | "1")),
            full_trust: inherited("EntryPoint") == Some("Windows.FullTrustApplication")
                || extension
                    .tag_name()
                    .namespace()
                    .is_some_and(|s| s.contains("/desktop/")),
        })
    })
}

fn display_name(package: &Package, full_name: &str, task: &Declaration<'_>) -> String {
    let name = task.name.trim();
    if let Some((scheme, key)) = name.split_once(':')
        && scheme.eq_ignore_ascii_case("ms-resource")
    {
        let uri = if key.starts_with("//") {
            name.to_owned()
        } else if key.starts_with('/') {
            format!("ms-resource://{key}")
        } else {
            format!("ms-resource:///resources/{key}")
        };
        let resource = crate::platform::windows::wide(&format!("@{{{full_name}?{uri}}}"));
        let mut buffer = [0u16; 1024];
        let result = unsafe {
            SHLoadIndirectString(
                resource.as_ptr(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                std::ptr::null(),
            )
        };
        if result >= 0
            && let Some(n) = buffer.iter().position(|v| *v == 0)
            && n > 0
        {
            return String::from_utf16_lossy(&buffer[..n]);
        }
    } else if !name.is_empty() {
        return name.to_owned();
    }
    package
        .DisplayName()
        .ok()
        .filter(|s| !s.is_empty())
        .map_or_else(|| task.id.to_owned(), |s| s.to_string_lossy())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum State {
    Default,
    Value(u32),
    Unknown,
}

impl State {
    fn read(value: io::Result<u32>) -> Self {
        match value {
            Ok(code @ 0..=4) => Self::Value(code),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Self::Default,
            _ => Self::Unknown,
        }
    }

    fn status(self, default_on: bool, policy: Option<bool>) -> (bool, bool, bool) {
        if let Some(enabled) = policy {
            return (enabled, false, true);
        }
        match self {
            Self::Value(3 | 4) => (self == Self::Value(4), false, true),
            Self::Value(code) => (code == 2, true, false),
            Self::Default => (default_on, true, false),
            Self::Unknown => (default_on, false, false),
        }
    }
}

fn policy(full_trust: bool) -> Option<bool> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(POLICIES, KEY_QUERY_VALUE | KEY_WOW64_64KEY)
        .ok()?;
    let kind = if full_trust { "FullTrust" } else { "Uwp" };
    let value = |name| {
        key.get_value::<u32, _>(format!("{name}{kind}StartupTasks"))
            .ok()
    };
    if value("Support") == Some(0) {
        return Some(false);
    }
    match value("Enable") {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

// Let Windows select the language and scale variant from the package's PRI.
// Use only the package's own installed PNG, never a remote URL.
fn logo_path(package: &Package, dir: &Path) -> Option<PathBuf> {
    let url = package.Logo().ok()?.AbsoluteUri().ok()?;
    if !url.to_string_lossy().starts_with("file:///") {
        return None;
    }
    let mut buffer = vec![0u16; 32768];
    let mut len = buffer.len() as u32;
    let hr = unsafe { PathCreateFromUrlW(url.as_ptr(), buffer.as_mut_ptr(), &mut len, 0) };
    if hr < 0 {
        return None;
    }
    let n = buffer.iter().position(|v| *v == 0)?;
    let path = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..n]));
    let relative = path.strip_prefix(dir).ok()?;
    if !relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
        || !path.extension()?.eq_ignore_ascii_case("png")
        || !path.is_file()
    {
        return None;
    }
    Some(path)
}

fn package_rows(package: &Package, list: &mut StartupInventory) -> io::Result<()> {
    if package.IsFramework().unwrap_or(false) || package.IsResourcePackage().unwrap_or(false) {
        return Ok(());
    }
    let installed = package.InstalledPath().map_err(os_error)?.to_os_string();
    let dir = Path::new(&installed);
    if !dir.is_absolute() {
        return Err(stale());
    }
    let xml = std::fs::read_to_string(dir.join("AppxManifest.xml"))?;
    if !xml.contains("StartupTask") {
        return Ok(());
    }
    let doc = roxmltree::Document::parse(&xml).map_err(io::Error::other)?;
    let id = package.Id().map_err(os_error)?;
    let family = id.FamilyName().map_err(os_error)?.to_string_lossy();
    let full = id.FullName().map_err(os_error)?.to_string_lossy();
    if !identifier(&family) {
        return Err(stale());
    }
    let hive = RegKey::predef(HKEY_CURRENT_USER);
    for task in declarations(&doc) {
        let key = format!(r"{family}\{}", task.id);
        let state = State::read(
            hive.open_subkey_with_flags(
                format!(r"{APP_DATA}\{key}"),
                KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            )
            .and_then(|k| k.get_value("State")),
        );
        let (enabled, editable, managed) = state.status(task.default_on, policy(task.full_trust));
        let command = if task.exe.is_empty() {
            family.clone()
        } else {
            dir.join(task.exe).to_string_lossy().into_owned()
        };
        let mut target = StartupTarget::new(
            Location::Package(state),
            &key,
            &[
                full.as_bytes(),
                command.as_bytes(),
                &[enabled as u8, task.full_trust as u8],
            ],
        );
        target.managed = managed;
        list.entries.push(Startup {
            name: display_name(package, &full, &task),
            icon_path: logo_path(package, dir),
            missing_file: false,
            source: tr::startup_package().into(),
            command,
            key,
            enabled,
            editable,
            target,
        });
    }
    Ok(())
}

pub(super) fn collect(list: &mut StartupInventory) -> io::Result<()> {
    let _apartment = Apartment::enter()?;
    let manager = PackageManager::new().map_err(os_error)?;
    let packages = manager
        .FindPackagesByUserSecurityId(&HSTRING::new())
        .map_err(os_error)?;
    for package in packages {
        if package_rows(&package, list).is_err() {
            list.warn(tr::startup_package());
        }
    }
    Ok(())
}

fn set_state(key: &RegKey, expected: State, on: bool) -> io::Result<()> {
    let current = State::read(key.get_value("State"));
    if current != expected || matches!(current, State::Value(3 | 4) | State::Unknown) {
        return Err(stale());
    }
    let code = if on { 2u32 } else { 1u32 };
    if on {
        key.set_value("UserEnabledStartupOnce", &1u32)?;
    }
    key.set_value("State", &code)?;
    verify(key.get_value::<u32, _>("State")? == code)
}

pub(super) fn set(item: &Startup, on: bool) -> io::Result<()> {
    let mut list = StartupInventory::default();
    collect(&mut list)?;
    let current = matching(&list, &item.target.signature, on, false)?;
    let (family, id) = current.key.split_once('\\').ok_or_else(stale)?;
    if !identifier(family) || !identifier(id) {
        return Err(stale());
    }
    let hive = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"{APP_DATA}\{family}\{id}");
    let flags = KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY;
    let Location::Package(expected) = current.target.location else {
        return Err(stale());
    };
    let key = match hive.open_subkey_with_flags(&path, flags) {
        Err(err) if err.kind() == io::ErrorKind::NotFound && expected == State::Default => {
            hive.create_subkey_with_flags(path, flags)?.0
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Err(stale()),
        other => other?,
    };
    set_state(&key, expected, on)
}

#[cfg(test)]
mod tests {
    use super::super::tests::Sandbox;
    use super::*;

    #[test]
    fn manifest_respects_app_defaults_extension_overrides_and_multiple_tasks() {
        let xml = r#"<Package xmlns="urn:root" xmlns:d="urn:desktop">
            <Application Executable="first.exe" EntryPoint="Windows.FullTrustApplication">
                <Extensions>
                    <d:Extension Category="windows.startupTask">
                        <d:StartupTask TaskId="First" DisplayName="Music" Enabled="true" />
                        <d:StartupTask TaskId="Second" DisplayName="ms-resource:App" />
                    </d:Extension>
                    <d:Extension Category="windows.startupTask" Executable="third.exe">
                        <d:StartupTask TaskId="Third" Enabled="false" />
                        <d:StartupTask TaskId="invalid\path" />
                    </d:Extension>
                    <d:Extension Category="windows.other"><d:StartupTask TaskId="Other" /></d:Extension>
                </Extensions>
            </Application></Package>"#;
        let doc = roxmltree::Document::parse(xml).unwrap();
        let tasks: Vec<_> = declarations(&doc).collect();
        assert_eq!(tasks.len(), 3);
        assert!(tasks[0].default_on && tasks[0].full_trust);
        assert_eq!(tasks[0].name, "Music");
        assert_eq!(tasks[1].exe, "first.exe");
        assert!(!tasks[1].default_on);
        assert_eq!(tasks[2].exe, "third.exe");
    }

    #[test]
    fn actual_state_takes_priority_over_manifest_and_respects_policy() {
        for code in 0..=4 {
            assert_eq!(
                State::Value(code).status(true, None),
                (matches!(code, 2 | 4), code <= 2, code >= 3)
            );
        }
        assert_eq!(
            State::Value(2).status(true, Some(false)),
            (false, false, true)
        );
        assert_eq!(State::Default.status(false, None), (false, true, false));
        assert_eq!(State::Default.status(true, None), (true, true, false));
        assert_eq!(State::read(Ok(7)).status(true, None), (true, false, false));
    }

    #[test]
    fn packaged_switches_round_trip_and_refuse_stale_or_policy_state() {
        let (_sandbox, key) = Sandbox::create();
        set_state(&key, State::Default, true).unwrap();
        assert_eq!(key.get_value::<u32, _>("State").unwrap(), 2);
        assert_eq!(
            key.get_value::<u32, _>("UserEnabledStartupOnce").unwrap(),
            1
        );
        assert!(set_state(&key, State::Value(0), false).is_err());
        set_state(&key, State::Value(2), false).unwrap();
        assert_eq!(key.get_value::<u32, _>("State").unwrap(), 1);
        for code in [3u32, 4] {
            key.set_value("State", &code).unwrap();
            assert!(set_state(&key, State::Value(code), false).is_err());
            assert_eq!(key.get_value::<u32, _>("State").unwrap(), code);
        }
    }
}
