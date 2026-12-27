use crate::data::Startup;
use anyhow::{Context, Result, ensure};
use winreg::{RegKey, RegValue, enums::*};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

fn approval(hive: &RegKey, group: &str, name: &str) -> (bool, bool) {
    let value = hive
        .open_subkey(format!(r"{APPROVED}\{group}"))
        .and_then(|key| key.get_raw_value(name));
    approval_state(value)
}

fn approval_state(value: std::io::Result<RegValue<'_>>) -> (bool, bool) {
    match value {
        Ok(raw) if raw.vtype == REG_BINARY => enabled(Some(raw.bytes.as_ref())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => enabled(None),
        // Never replace an unreadable or non-binary value with a new approval.
        _ => (true, false),
    }
}

fn enabled(bytes: Option<&[u8]>) -> (bool, bool) {
    match bytes {
        None => (true, true),
        Some(b) if b.len() == 12 && matches!(b[0], 2 | 3) => (b[0] == 2, true),
        Some(b) => (b.first().is_none_or(|v| v & 1 == 0), false),
    }
}

// Registry value names often contain an opaque profile identifier. Keep that
// identifier in the key, but present a recognizable executable in the table.
fn title(value_name: &str, command: &str) -> String {
    let command = command.trim_start();
    let path = if let Some(rest) = command.strip_prefix('"') {
        rest.split_once('"').map_or(rest, |(path, _)| path)
    } else {
        command
            .to_ascii_lowercase()
            .find(".exe")
            .map_or(command, |end| &command[..end + 4])
    };
    let file = path.rsplit(['\\', '/']).next().unwrap_or_default();
    if let Some((name, _)) = crate::monitor::app_identity(file) {
        return name.to_owned();
    }
    match file.to_ascii_lowercase().as_str() {
        "browser.exe" if path.to_lowercase().contains("yandex") => "Яндекс Браузер".into(),
        "securityhealthsystray.exe" => "Безопасность Windows".into(),
        "onedrivesetup.exe" => "Установка OneDrive".into(),
        "onedrive.exe" => "Microsoft OneDrive".into(),
        "steam.exe" => "Steam".into(),
        _ => value_name.to_owned(),
    }
}

pub fn startup() -> Result<Vec<Startup>> {
    let mut list = Vec::new();
    for (root, flags, group, source) in [
        (HKEY_CURRENT_USER, 0, "Run", "Пользователь"),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, "Run", "Компьютер"),
        (
            HKEY_LOCAL_MACHINE,
            KEY_WOW64_32KEY,
            "Run32",
            "Компьютер · 32 бит",
        ),
    ] {
        let hive = RegKey::predef(root);
        let Ok(run) = hive.open_subkey_with_flags(RUN, KEY_READ | flags) else {
            continue;
        };
        for (name, value) in run.enum_values().flatten() {
            if name.is_empty() || !matches!(value.vtype, REG_SZ | REG_EXPAND_SZ) {
                continue;
            }
            let command = value.to_string();
            let (on, known) = approval(&hive, group, &name);
            list.push(Startup {
                name: title(&name, &command),
                source: source.into(),
                key: format!("{group}/{name}"),
                command,
                enabled: on,
                editable: root == HKEY_CURRENT_USER && known,
            });
        }
    }
    for (var, personal) in [("APPDATA", true), ("ProgramData", false)] {
        let Some(base) = std::env::var_os(var) else {
            continue;
        };
        let folder =
            std::path::PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let file = entry.file_name().to_string_lossy().into_owned();
            if !path.is_file() || file.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let root = if personal {
                HKEY_CURRENT_USER
            } else {
                HKEY_LOCAL_MACHINE
            };
            let (on, known) = approval(&RegKey::predef(root), "StartupFolder", &file);
            list.push(Startup {
                name: path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                source: if personal {
                    "Папка пользователя"
                } else {
                    "Общая папка"
                }
                .into(),
                key: format!("StartupFolder/{file}"),
                command: path.to_string_lossy().into_owned(),
                enabled: on,
                editable: personal && known,
            });
        }
    }
    Ok(list)
}

pub fn set_startup(item: &Startup, on: bool) -> Result<()> {
    ensure!(
        item.editable && startup()?.contains(item),
        "Запись автозагрузки изменилась или защищена. Обновите список"
    );
    let (group, name) = item
        .key
        .split_once('/')
        .context("Неверная запись автозагрузки")?;
    ensure!(matches!(group, "Run" | "StartupFolder"), "Запись защищена");
    let (key, _) =
        RegKey::predef(HKEY_CURRENT_USER).create_subkey(format!(r"{APPROVED}\{group}"))?;
    let mut bytes = vec![0u8; 12];
    bytes[0] = if on { 2 } else { 3 };
    if !on {
        let elapsed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
        let filetime = elapsed.as_nanos() as u64 / 100 + 116_444_736_000_000_000;
        bytes[4..].copy_from_slice(&filetime.to_le_bytes());
    }
    key.set_raw_value(
        name,
        &RegValue {
            bytes: bytes.into(),
            vtype: REG_BINARY,
        },
    )?;
    Ok(())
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
            "Яндекс Браузер"
        );
    }
    #[test]
    fn leave_unrecognized_and_managed_states_read_only() {
        let text = RegValue {
            bytes: vec![2; 12].into(),
            vtype: REG_SZ,
        };
        assert!(!approval_state(Ok(text)).1);
        assert!(!approval_state(Err(std::io::ErrorKind::PermissionDenied.into())).1);
        assert_eq!(
            approval_state(Err(std::io::ErrorKind::NotFound.into())),
            (true, true)
        );
        assert_eq!(enabled(None), (true, true));
        assert_eq!(enabled(Some(&[3; 12])), (false, true));
        assert_eq!(enabled(Some(&[2; 12])), (true, true));
        assert!(!enabled(Some(&[6; 12])).1);
        assert!(!enabled(Some(&[3])).1);
    }
}
