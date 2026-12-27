//! Exercise the public XDG adapter in a process with its own configuration directories.
#![cfg(target_os = "linux")]

use std::{env, fs, path::Path, process::Command};
use tasker::platform;

const FIXTURE: &str = "TASKER_TEST_XDG_ROOT";
const DESKTOP: &str = "[Desktop Entry]\nType=Application\nName=Test\nName[ru]=Проверка\nExec=/bin/true\n[Desktop Action Help]\nHidden=true\n";

#[test]
fn xdg_user_override() {
    // Configure the child before launching it. Changing the environment of the
    // multithreaded Rust test harness would affect unrelated tests.
    if let Some(root) = env::var_os(FIXTURE) {
        exercise_override(Path::new(&root));
        return;
    }
    let root = env::temp_dir().join(format!("tasker-test-xdg-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", "xdg_user_override", "--nocapture"])
        .env(FIXTURE, &root)
        .env("LANGUAGE", "ru_RU.UTF-8")
        .env("HOME", &root)
        .env("XDG_CONFIG_HOME", root.join("user"))
        .env("XDG_CONFIG_DIRS", root.join("system"))
        .status();
    fs::remove_dir_all(&root).unwrap();
    assert!(status.unwrap().success());
}

fn exercise_override(root: &Path) {
    let user = root.join("user");
    let system = root.join("system");
    assert_eq!(env::var_os("XDG_CONFIG_HOME").unwrap(), user);
    assert_eq!(env::var_os("XDG_CONFIG_DIRS").unwrap(), system);
    let system_file = system.join("autostart/tasker-test.desktop");
    let user_file = user.join("autostart/tasker-test.desktop");
    fs::create_dir_all(system_file.parent().unwrap()).unwrap();
    fs::write(&system_file, DESKTOP).unwrap();

    let read = || {
        let rows = platform::startup().unwrap();
        assert_eq!(rows.len(), 1);
        rows.into_iter().next().unwrap()
    };
    let original = read();
    assert_eq!(original.name, "Проверка");
    assert!(original.enabled && original.editable);
    platform::set_startup(&original, false).unwrap();
    assert!(platform::set_startup(&original, true).is_err());
    let disabled = read();
    assert!(!disabled.enabled);
    assert_eq!(Path::new(&disabled.key), user_file);
    platform::set_startup(&disabled, true).unwrap();
    assert!(read().enabled);
    assert_eq!(fs::read_to_string(&system_file).unwrap(), DESKTOP);
    let text = fs::read_to_string(&user_file).unwrap();
    assert!(text.contains("Exec=/bin/true\n[Desktop Action Help]\nHidden=true\n"));
}
