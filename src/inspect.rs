//! Optional, potentially expensive lookups performed only on request.
use crate::{data::ProcessKey, i18n::text as tr};
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug)]
pub struct Details {
    pub command: Option<String>,
    pub cwd: Option<PathBuf>,
    pub virtual_memory: u64,
    pub started: u64,
}

pub fn details(key: ProcessKey) -> Result<Details> {
    let pid = Pid::from_u32(key.pid);
    let mut system = System::new().context(tr::system_info_failed())?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing()
            .with_memory()
            .with_cmd(UpdateKind::Always)
            .with_cwd(UpdateKind::Always)
            .without_tasks(),
    );
    let process = system.process(pid).context(tr::process_exited())?;
    let started = process.start_time();
    ensure!(started != 0 && key.started != 0, tr::process_inaccessible());
    #[cfg(windows)]
    if key.started > 116_444_736_000_000_000 {
        // The Windows monitor retains the full FILETIME. Verify it too, even
        // when the second-resolution time from sysinfo would have matched.
        let facts = crate::platform::process_facts();
        ensure!(
            facts
                .counters
                .get(&key.pid)
                .is_some_and(|c| c.creation == key.started)
                && key.started / 10_000_000 == started + 11_644_473_600,
            tr::stale_pid()
        );
    } else {
        ensure!(started == key.started, tr::stale_pid());
    }
    #[cfg(not(windows))]
    ensure!(started == key.started, tr::stale_pid());
    let command = process
        .cmd()
        .iter()
        .map(|arg| {
            let value = arg.to_string_lossy();
            if value.is_empty() || value.contains(char::is_whitespace) {
                format!("\"{value}\"")
            } else {
                value.into_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(Details {
        command: (!command.is_empty()).then_some(command),
        cwd: process.cwd().map(Path::to_owned),
        virtual_memory: process.virtual_memory(),
        started,
    })
}

#[derive(Default, Debug)]
pub struct FileUsers {
    pub pids: Vec<u32>,
    pub limited: bool,
    #[cfg(windows)]
    started: std::collections::HashMap<u32, u64>,
}

impl FileUsers {
    pub fn matches(&self, key: ProcessKey) -> bool {
        // Restart Manager returns a creation FILETIME as well as a PID. A
        // paused Tasker snapshot can still contain the previous PID owner.
        #[cfg(windows)]
        {
            self.started.get(&key.pid).is_some_and(|&time| {
                time != 0
                    && (time == key.started
                        || time / 10_000_000 == key.started.saturating_add(11_644_473_600))
            })
        }
        #[cfg(not(windows))]
        {
            self.pids.binary_search(&key.pid).is_ok()
        }
    }
}

pub fn file_users(path: &Path) -> Result<FileUsers> {
    let file = std::fs::metadata(path)?;
    ensure!(file.is_file(), tr::choose_file());
    let mut result = owners(path)?;
    result.pids.sort_unstable();
    result.pids.dedup();
    Ok(result)
}

#[cfg(target_os = "linux")]
fn owners(path: &Path) -> Result<FileUsers> {
    use std::{fs, io::ErrorKind, os::unix::fs::MetadataExt};
    let file = fs::metadata(path)?;
    let mut result = FileUsers::default();
    for dir in fs::read_dir("/proc")?.flatten() {
        let Ok(pid) = dir.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let descriptors = match fs::read_dir(dir.path().join("fd")) {
            Ok(fds) => fds,
            Err(e) => {
                result.limited |= e.kind() == ErrorKind::PermissionDenied;
                continue;
            }
        };
        // Compare device and inode, so aliases and hard links work as well.
        for fd in descriptors.flatten() {
            match fs::metadata(fd.path()) {
                Ok(m) if m.dev() == file.dev() && m.ino() == file.ino() => {
                    result.pids.push(pid);
                    break;
                }
                Err(e) if e.kind() == ErrorKind::PermissionDenied => result.limited = true,
                _ => {}
            }
        }
    }
    Ok(result)
}

#[cfg(target_os = "macos")]
fn owners(path: &Path) -> Result<FileUsers> {
    use std::process::Command;
    let mut cmd = Command::new("/usr/sbin/lsof");
    cmd.args(["-nP", "-Fp", "--"]).arg(path);
    let output = crate::probe::run(&mut cmd, 8)?;
    // lsof returns 1 for an empty selection as well as for errors.
    if !output.status.success() && !(output.status.code() == Some(1) && output.stderr.is_empty()) {
        anyhow::bail!("{}", output.error("lsof"));
    }
    let pids = output
        .stdout
        .lines()
        .filter_map(|line| line.strip_prefix('p')?.parse().ok())
        .collect();
    Ok(FileUsers {
        pids,
        limited: !output.stderr.is_empty(),
    })
}

#[cfg(windows)]
fn owners(path: &Path) -> Result<FileUsers> {
    use std::{io, os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::{
        Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS},
        System::RestartManager::*,
    };

    struct Session(u32);
    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: this is a successfully started, uniquely owned RM session.
            unsafe {
                RmEndSession(self.0);
            }
        }
    }
    fn check(code: u32) -> io::Result<()> {
        if code == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(code as i32))
        }
    }

    let path = std::path::absolute(path)?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut handle = 0;
    let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
    // SAFETY: all buffers are live and sized for the requested entries. The
    // session only queries owners and never calls RmShutdown or RmRestart.
    unsafe {
        check(RmStartSession(&mut handle, 0, key.as_mut_ptr()))?;
        let session = Session(handle);
        check(RmRegisterResources(
            session.0,
            1,
            &wide.as_ptr(),
            0,
            ptr::null(),
            0,
            ptr::null(),
        ))?;
        let mut rows = Vec::<RM_PROCESS_INFO>::new();
        for _ in 0..5 {
            let mut used = rows.len() as u32;
            let (mut needed, mut reasons) = (0, 0);
            let buffer = if rows.is_empty() {
                ptr::null_mut()
            } else {
                rows.as_mut_ptr()
            };
            let code = RmGetList(session.0, &mut needed, &mut used, buffer, &mut reasons);
            if code == ERROR_MORE_DATA {
                rows.resize_with(needed as usize, Default::default);
                continue;
            }
            check(code)?;
            let mut owners = FileUsers::default();
            for row in rows.iter().take(used as usize) {
                let pid = row.Process.dwProcessId;
                let time = row.Process.ProcessStartTime;
                let started =
                    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
                owners.pids.push(pid);
                owners.started.insert(pid, started);
            }
            return Ok(owners);
        }
    }
    Err(io::Error::from_raw_os_error(ERROR_MORE_DATA as i32).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn details_reject_an_unrelated_start_time() {
        assert!(
            details(ProcessKey {
                pid: std::process::id(),
                started: 1
            })
            .is_err()
        );
    }
    #[cfg(windows)]
    #[test]
    fn restart_manager_finds_the_running_test_binary() {
        let path = std::env::current_exe().unwrap();
        let result = file_users(&path).unwrap();
        let pid = std::process::id();
        let creation = crate::platform::process_facts().counters[&pid].creation;
        assert!(
            result.matches(ProcessKey {
                pid,
                started: creation
            }),
            "{result:?}"
        );
        assert!(!result.matches(ProcessKey {
            pid,
            started: creation + 1
        }));
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn open_handles_are_found_even_for_a_symlink() {
        let path = std::env::current_exe().unwrap();
        let _file = std::fs::File::open(path).unwrap();
        let result = file_users(Path::new("/proc/self/exe")).unwrap();
        assert!(result.pids.contains(&std::process::id()));
    }
    #[test]
    fn file_search_never_recurses_into_directories() {
        assert!(file_users(Path::new(".")).is_err());
    }
}
