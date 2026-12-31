//! Bound optional CLI queries in time and space. Never pass a command to a shell.
use crate::i18n::text as tr;
use anyhow::{Context, Result, bail, ensure};
use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

pub struct Output {
    pub status: ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    pub fn error(&self, name: &str) -> String {
        if self.stderr.trim().is_empty() {
            tr::command_exited(name, self.status)
        } else {
            self.stderr.trim().chars().take(400).collect()
        }
    }
}

fn decode(bytes: &[u8]) -> String {
    // wsl.exe can return unmarked UTF-16LE even when the console is UTF-8.
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.contains(&0) {
        let words = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect::<Vec<_>>();
        String::from_utf16_lossy(&words)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
    .trim_start_matches('\u{feff}')
    .to_owned()
}

fn drain(stream: impl Read + Send + 'static) -> Receiver<Result<String>> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send((|| {
            const LIMIT: u64 = 4 * 1024 * 1024;
            let mut bytes = Vec::new();
            stream.take(LIMIT + 1).read_to_end(&mut bytes)?;
            ensure!(bytes.len() as u64 <= LIMIT, tr::probe_output_large());
            Ok(decode(&bytes))
        })());
    });
    receive
}

pub fn run(cmd: &mut Command, seconds: u64) -> Result<Output> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    }
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| tr::launch_failed(cmd.get_program().to_string_lossy()))?;
    let stdout = drain(child.stdout.take().unwrap());
    let stderr = drain(child.stderr.take().unwrap());
    let timed_out = || tr::probe_timeout(cmd.get_program().to_string_lossy());
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!(timed_out());
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let get = |receiver: Receiver<Result<String>>| {
        receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .with_context(timed_out)?
    };
    Ok(Output {
        status,
        stdout: get(stdout)?,
        stderr: get(stderr)?,
    })
}

pub fn text(cmd: &mut Command, seconds: u64) -> Result<String> {
    let output = run(cmd, seconds)?;
    ensure!(
        output.status.success(),
        output.error(&cmd.get_program().to_string_lossy())
    );
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wsl_and_utf8_output_keep_localized_names() {
        let expected = "Ubuntu 日本語\r\n";
        let wide = expected
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        assert_eq!(decode(&wide), expected);
        assert_eq!(decode(expected.as_bytes()), expected);
    }
}
