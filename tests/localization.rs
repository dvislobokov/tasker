//! Exercise the real startup path in separate processes, without a desktop session.
use std::process::Command;

fn tasker() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tasker"))
}

fn language(command: &mut Command) -> String {
    let output = command.arg("--print-language").output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn language_override_applies_to_one_launch() {
    let default = language(&mut tasker());
    assert_eq!(default, tasker::i18n::current().code());
    for (tag, expected) in [
        ("en-US", "en"),
        ("ru_RU.UTF-8", "ru"),
        ("es-419", "es"),
        ("it-CH", "it"),
        ("ja-JP", "ja"),
        ("de-DE", "en"),
        ("", "en"),
    ] {
        assert_eq!(
            language(tasker().args(["--language", tag])),
            expected,
            "{tag}"
        );
    }
    assert_eq!(language(&mut tasker()), default);
}

#[test]
fn localized_ui_and_worker_messages() {
    // Each launch selects its language once. Separate processes also exercise
    // translations on the worker thread without racing the other tests.
    const FIXTURE: &str = "TASKER_TEST_LANGUAGE";
    let examples = [
        ("en-US", "Processes", "Disk 7", "1.50 GB"),
        ("ru-RU", "Процессы", "Диск 7", "1,50 ГБ"),
        ("es-AR", "Procesos", "Disco 7", "1,50 GB"),
        ("it-IT", "Processi", "Disco 7", "1,50 GB"),
        ("ja-JP", "プロセス", "ディスク 7", "1.50 GB"),
        ("pt-BR", "Processes", "Disk 7", "1.50 GB"),
    ];
    if let Ok(tag) = std::env::var(FIXTURE) {
        let (_, title, disk, size) = examples.iter().copied().find(|row| row.0 == tag).unwrap();
        tasker::i18n::select(&tag);
        use tasker::i18n::text as tr;
        assert_eq!(tr::processes(), title);
        assert_eq!(
            std::thread::spawn(|| tr::disk_number(7)).join().unwrap(),
            disk
        );
        assert_eq!(tasker::data::memory(1536 << 20), size);
        let warning = tr::terminate_warning("テスト {1}", 278);
        assert!(warning.starts_with("テスト {1} · PID 278\n"));
        return;
    }
    for (tag, ..) in examples {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "localized_ui_and_worker_messages"])
            .env(FIXTURE, tag)
            .output()
            .unwrap();
        assert!(output.status.success(), "{tag}: {output:?}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn follows_system_locale_and_falls_back_to_english() {
    for (tag, expected) in [
        ("en_GB.UTF-8", "en"),
        ("ru_RU.UTF-8", "ru"),
        ("es_MX.UTF-8", "es"),
        ("it_IT.UTF-8", "it"),
        ("ja_JP.UTF-8", "ja"),
        ("pl_PL.UTF-8", "en"),
        ("C", "en"),
        ("", "en"),
    ] {
        let mut command = tasker();
        for key in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
            command.env_remove(key);
        }
        if !tag.is_empty() {
            command.env("LANG", tag);
        }
        assert_eq!(language(&mut command), expected, "{tag}");
    }
    assert_eq!(
        language(tasker().env("LANGUAGE", "it_IT:en").env("LANG", "es_ES")),
        "it"
    );
}
