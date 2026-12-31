//! Prefer the same FileDescription shown in Windows Task Manager. Only read
//! resources from local .exe files; never launch a command to resolve a name.
use super::{Location, registry};
use crate::data::Startup;
use crate::platform::windows::{icons::local_executable, wide};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
    System::Environment::ExpandEnvironmentStringsW,
};

fn expanded_path(s: &str) -> Option<PathBuf> {
    if !s.contains('%') {
        return Some(PathBuf::from(s));
    }
    let input = wide(s);
    unsafe {
        let n = ExpandEnvironmentStringsW(input.as_ptr(), null_mut(), 0);
        if !(2..=32768).contains(&n) {
            return None;
        }
        let mut path = vec![0u16; n as usize];
        if ExpandEnvironmentStringsW(input.as_ptr(), path.as_mut_ptr(), n) != n {
            return None;
        }
        Some(PathBuf::from(OsString::from_wide(&path[..path.len() - 1])))
    }
}

fn description(path: &[u16]) -> Option<String> {
    let n = unsafe { GetFileVersionInfoSizeW(path.as_ptr(), null_mut()) };
    if !(1..=4_194_304).contains(&n) {
        return None;
    }
    let mut buffer = vec![0u32; (n as usize).div_ceil(4)];
    if unsafe { GetFileVersionInfoW(path.as_ptr(), 0, n, buffer.as_mut_ptr().cast()) } == 0 {
        return None;
    }
    // VerQueryValue returns byte counts for translations and character counts
    // for strings. Both pointers refer to this version resource.
    let query = |key: &str, unit: usize| {
        let mut out = null_mut();
        let mut count = 0;
        if unsafe {
            VerQueryValueW(
                buffer.as_ptr().cast(),
                wide(key).as_ptr(),
                &mut out,
                &mut count,
            )
        } == 0
        {
            return None;
        }
        let bytes = (count as usize).checked_mul(unit)?;
        let offset = (out as usize).checked_sub(buffer.as_ptr() as usize)?;
        if !offset.is_multiple_of(2) || offset.checked_add(bytes)? > n as usize {
            return None;
        }
        Some(unsafe { std::slice::from_raw_parts(out.cast::<u16>(), bytes / 2) })
    };
    for pair in query(r"\VarFileInfo\Translation", 1)?.as_chunks::<2>().0 {
        let key = format!(
            r"\StringFileInfo\{:04x}{:04x}\FileDescription",
            pair[0], pair[1]
        );
        if let Some(raw) = query(&key, 2) {
            let value = String::from_utf16_lossy(raw);
            let title = value.trim_end_matches('\0').trim();
            if !title.is_empty() && !title.chars().any(char::is_control) {
                return Some(title.to_owned());
            }
        }
    }
    None
}

pub(super) fn prepare(item: &mut Startup) {
    if item.icon_path.is_some() {
        return;
    }
    let path = match item.target.location {
        Location::Run(_) | Location::Once(_) | Location::Policy(_) => {
            expanded_path(registry::command_path(&item.command))
        }
        Location::Package(_) | Location::Folder(_) => Some(PathBuf::from(&item.command)),
        Location::Scheduled => None,
    };
    let Some(path) = path else { return };
    let Some(filename) = local_executable(&path) else {
        return;
    };
    let registry_entry = matches!(
        item.target.location,
        Location::Run(_) | Location::Once(_) | Location::Policy(_)
    );
    if matches!(path.try_exists(), Ok(false)) {
        // Keep orphaned Run entries switchable. Windows uses the file's stem
        // when there is no version resource and the value name is opaque.
        if registry_entry && let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            item.name = missing_title(&item.key, stem);
        }
        // Packaged startup tasks are owned by the package even when their
        // declared executable is not directly accessible as a normal file.
        if !matches!(item.target.location, Location::Package(_)) {
            // A packaged app may launch via a virtual location or an external host.
            // Its Windows startup declaration remains valid without a local EXE.
            item.missing_file = registry_entry;
        }
        return;
    }
    if registry_entry && let Some(title) = description(&filename) {
        item.name = title;
    }
    item.icon_path = Some(path);
}

fn missing_title(key: &str, stem: &str) -> String {
    if key.eq_ignore_ascii_case(stem) {
        return key.to_owned();
    }
    let mut name = stem.to_owned();
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_files_keep_a_searchable_display_name() {
        assert_eq!(missing_title("BrowserAutoLaunch_123", "browser"), "Browser");
        assert_eq!(
            missing_title("OneDriveSetup", "onedrivesetup"),
            "OneDriveSetup"
        );
    }

    #[test]
    fn resolves_quoted_commands_and_ignores_network_executables() {
        let path = registry::command_path(r#""%SystemRoot%\System32\notepad.exe" /a"#);
        let path = expanded_path(path).unwrap();
        assert!(path.is_absolute() && path.ends_with("notepad.exe"));
        assert!(local_executable(std::path::Path::new(r"\\server\share\Lightshot.exe")).is_none());
        assert!(local_executable(std::path::Path::new("notepad.exe")).is_none());
    }
}
