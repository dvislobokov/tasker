use crate::i18n::text as tr;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessView {
    #[default]
    Applications,
    Tree,
    Flat,
}

/// Persist the user's choice, never the transient appearance reported by the OS.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    #[serde(other)]
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    pub theme: ThemeMode,
    pub interval: u64,
    pub compact: bool,
    pub bars: bool,
    pub collapsed: bool,
    pub process_view: ProcessView,
    /// PID, owner, CPU, memory, disk, network, GPU, read, write. Name stays visible.
    #[serde(deserialize_with = "read_columns")]
    pub columns: [bool; 9],
    /// Local executable paths, only for applications explicitly pinned by the user.
    pub pins: Vec<String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            interval: 2,
            compact: false,
            bars: true,
            collapsed: false,
            process_view: ProcessView::Applications,
            columns: [true, true, true, true, true, true, true, false, false],
            pins: Vec::new(),
        }
    }
}

// Keep existing column choices and pinned paths when a release adds a new column.
fn read_columns<'de, D: serde::Deserializer<'de>>(input: D) -> Result<[bool; 9], D::Error> {
    let mut columns = Preferences::default().columns;
    for (out, value) in columns.iter_mut().zip(Vec::<bool>::deserialize(input)?) {
        *out = value;
    }
    Ok(columns)
}

pub fn config_dir() -> Option<PathBuf> {
    let dir = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(windows) {
        dir("APPDATA").map(|p| p.join("Tasker"))
    } else if cfg!(target_os = "macos") {
        dir("HOME").map(|p| p.join("Library/Application Support/Tasker"))
    } else {
        dir("XDG_CONFIG_HOME")
            .or_else(|| dir("HOME").map(|p| p.join(".config")))
            .map(|p| p.join("tasker"))
    }
}

impl Preferences {
    pub fn load() -> Self {
        let Some(dir) = config_dir() else {
            return Self::default();
        };
        let mut prefs: Self = fs::read(dir.join("preferences.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if !matches!(prefs.interval, 1 | 2 | 5) {
            prefs.interval = 2;
        }
        prefs
    }
    pub fn save(&self) -> Result<()> {
        let dir = config_dir().context(tr::no_config_dir())?;
        fs::create_dir_all(&dir)?;
        write_atomic(
            &dir.join("preferences.json"),
            &serde_json::to_vec_pretty(self)?,
        )
    }
}

/// Write alongside the destination first. A failed operation leaves the original intact.
pub fn write_atomic(path: &Path, content: &[u8]) -> Result<()> {
    ensure!(!path.is_symlink(), tr::cannot_modify_symlink());
    let file = path
        .file_name()
        .context(tr::missing_filename())?
        .to_string_lossy();
    let tmp = path.with_file_name(format!(".{file}.{}.tmp", std::process::id()));
    let mut out = OpenOptions::new().create_new(true).write(true).open(&tmp)?;
    let result = (|| -> Result<()> {
        if let Ok(meta) = fs::metadata(path) {
            out.set_permissions(meta.permissions())?;
        }
        out.write_all(content)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_fields_have_defaults() {
        let p: Preferences = serde_json::from_str(r#"{"compact":true}"#).unwrap();
        assert!(p.bars && p.compact);
        assert_eq!(p.theme, ThemeMode::System);
        assert_eq!(p.process_view, ProcessView::Applications);
        assert!(p.columns[..7].iter().all(|v| *v));
        assert_eq!(p.interval, 2);
        let legacy: Preferences = serde_json::from_str(
            r#"{"columns":[false,true,false,true,true,true],"pins":["Tasker"]}"#,
        )
        .unwrap();
        assert_eq!(
            legacy.columns,
            [false, true, false, true, true, true, true, false, false]
        );
        assert_eq!(legacy.pins, ["Tasker"]);
    }
    #[test]
    fn theme_round_trips_and_unknown_modes_keep_other_settings() {
        for (mode, name) in [
            (ThemeMode::System, "system"),
            (ThemeMode::Light, "light"),
            (ThemeMode::Dark, "dark"),
        ] {
            let prefs = Preferences {
                theme: mode,
                ..Preferences::default()
            };
            let value = serde_json::to_value(&prefs).unwrap();
            assert_eq!(value["theme"], name);
            assert_eq!(serde_json::from_value::<Preferences>(value).unwrap(), prefs);
        }
        let prefs: Preferences = serde_json::from_str(
            r#"{"theme":"unknown","compact":true,"interval":5,"pins":["Tasker"]}"#,
        )
        .unwrap();
        assert_eq!(prefs.theme, ThemeMode::System);
        assert!(prefs.compact);
        assert_eq!(prefs.interval, 5);
        assert_eq!(prefs.pins, ["Tasker"]);
    }

    #[test]
    fn writes_complete_settings_and_supports_unicode() {
        let file =
            std::env::temp_dir().join(format!("tasker-test-{}-prefs.json", std::process::id()));
        let mut p = Preferences::default();
        p.pins.push("Тестовая программа".into());
        for v in [1, 5] {
            p.interval = v;
            write_atomic(&file, &serde_json::to_vec(&p).unwrap()).unwrap();
            assert_eq!(
                p,
                serde_json::from_slice::<Preferences>(&fs::read(&file).unwrap()).unwrap()
            );
        }
        fs::remove_file(file).unwrap();
    }
}
