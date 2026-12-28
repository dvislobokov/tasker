use super::protected_job;
use crate::data::ServiceAction;
use crate::i18n::text as tr;
use crate::platform::command_result;
use anyhow::{Result, ensure};
use std::process::{Command, Output};

// No label is interpolated into AppleScript. Quote each argument for the privileged shell.
const AUTHORIZE: &str = r#"on run argv
    set commandText to "/bin/launchctl"
    repeat with theArgument in argv
        set commandText to commandText & " " & quoted form of (contents of theArgument)
    end repeat
    try
        do shell script commandText with administrator privileges
    on error number -128
        return "cancelled"
    end try
    return "ok"
end run"#;

fn access_denied(result: &Output) -> bool {
    let Some(code) = result.status.code() else {
        return false;
    };
    let detail = String::from_utf8_lossy(&result.stderr).to_ascii_lowercase();
    // EPERM shares exit code 1 with generic failures. Don't retry a missing or invalid job.
    code == libc::EACCES
        || (code == libc::EPERM && detail.trim().is_empty())
        || [
            "operation not permitted",
            "permission denied",
            "not privileged",
            "not authorized",
        ]
        .iter()
        .any(|reason| detail.contains(reason))
}

pub(crate) fn execute(
    uid: u32,
    name: &str,
    action: ServiceAction,
    mut run: impl FnMut(&mut Command) -> Result<Output>,
) -> Result<()> {
    ensure!(!protected_job(name), tr::protected_service());
    // Resolve the original GUI domain before authorization. A bare "stop label" under
    // root could otherwise operate on a different job in the system domain.
    let target = format!("gui/{uid}/{name}");
    let args: &[&str] = match action {
        ServiceAction::Start => &["kickstart", &target],
        ServiceAction::Stop => &["kill", "SIGTERM", &target],
        ServiceAction::Restart => &["kickstart", "-k", &target],
        ServiceAction::Automatic(true) => &["enable", &target],
        ServiceAction::Automatic(false) => &["disable", &target],
    };

    let mut command = Command::new("/bin/launchctl");
    command.env("LC_ALL", "C").args(args);
    let result = run(&mut command)?;
    if result.status.success() || uid == 0 || !access_denied(&result) {
        return command_result(&command, result).map(drop);
    }

    let mut prompt = Command::new("/usr/bin/osascript");
    prompt.args(["-e", AUTHORIZE]).args(args);
    let result = run(&mut prompt)?;
    let response = command_result(&prompt, result)?;
    ensure!(
        response.trim() != "cancelled",
        tr::authorization_cancelled()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    fn response(code: i32, stdout: &str, stderr: &str) -> Result<Output> {
        Ok(Output {
            status: ExitStatus::from_raw(code << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        })
    }

    #[test]
    fn permission_retry_keeps_the_same_gui_job_and_exact_arguments() {
        let label = "org.example.user's $(echo job)";
        let target = format!("gui/501/{label}");
        for (action, expected) in [
            (ServiceAction::Start, &["kickstart", &target][..]),
            (ServiceAction::Stop, &["kill", "SIGTERM", &target]),
            (ServiceAction::Restart, &["kickstart", "-k", &target]),
            (ServiceAction::Automatic(true), &["enable", &target]),
            (ServiceAction::Automatic(false), &["disable", &target]),
        ] {
            let mut calls = 0;
            execute(501, label, action, |command| {
                calls += 1;
                if calls == 1 {
                    assert_eq!(command.get_program(), "/bin/launchctl");
                    assert!(command.get_args().eq(expected.iter().copied()));
                    response(1, "", "Kill failed: 1: Operation not permitted")
                } else {
                    assert_eq!(command.get_program(), "/usr/bin/osascript");
                    let mut args = command.get_args();
                    assert_eq!(args.next().unwrap(), "-e");
                    assert_eq!(args.next().unwrap(), AUTHORIZE);
                    assert!(args.eq(expected.iter().copied()));
                    response(0, "ok\n", "")
                }
            })
            .unwrap();
            assert_eq!(calls, 2);
        }
    }

    #[test]
    fn only_a_permission_denial_may_prompt_and_cancellation_is_final() {
        for label in [
            "com.apple.critical",
            "application.example",
            "other/job",
            "-k",
            "",
        ] {
            assert!(execute(501, label, ServiceAction::Stop, |_| panic!("protected job")).is_err());
        }
        for (uid, code, message) in [
            (501, 0, ""),
            (501, 1, "Could not find service"),
            (0, 13, "Permission denied"),
        ] {
            let mut calls = 0;
            let result = execute(uid, "org.example", ServiceAction::Stop, |_| {
                calls += 1;
                response(code, "", message)
            });
            assert_eq!(calls, 1);
            assert_eq!(result.is_ok(), code == 0);
        }
        let mut calls = 0;
        let err = execute(501, "org.example", ServiceAction::Stop, |_| {
            calls += 1;
            if calls == 1 {
                response(13, "", "Permission denied")
            } else {
                response(0, "cancelled\n", "")
            }
        })
        .unwrap_err();
        assert_eq!(calls, 2);
        assert_eq!(err.to_string(), tr::authorization_cancelled());
    }
}
