//! Per-session notification-area host. The shortcut is only bound while its
//! tray icon is present. Dropping the binding restores the Windows shortcut.
use super::{command, input, registered, remove, user};
use crate::i18n::text as tr;
use crate::platform::windows::{Handle, wide};
use anyhow::{Result, ensure};
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::{
            LibraryLoader::GetModuleHandleW,
            SystemInformation::GetSystemDirectoryW,
            Threading::{
                CreateMutexW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW, WaitForInputIdle,
            },
        },
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

const CLASS: *const u16 = w!("org.tasker.Tasker.ShortcutHost");
const READY: *const u16 = w!("Tasker Ctrl+Shift+Esc");
const TRAY: u32 = WM_APP + 1;
pub(super) const OPEN: u32 = WM_APP + 2;
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static OPENING: AtomicBool = AtomicBool::new(false);

// A window title alone must never authorize controlling another process.
fn same_program(window: HWND) -> bool {
    if window.is_null() {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(window, &mut pid);
        let Ok(process) = Handle::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid))
        else {
            return false;
        };
        let mut path = vec![0u16; 32768];
        let mut length = path.len() as u32;
        QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut length) != 0
            && OsString::from_wide(&path[..length as usize]) == exe.as_os_str()
    }
}

fn host_window() -> Option<HWND> {
    let win = unsafe { FindWindowW(CLASS, READY) };
    same_program(win).then_some(win)
}

pub(super) fn running() -> bool {
    host_window().is_some()
}

pub(super) fn stop() -> Result<()> {
    if let Some(window) = host_window() {
        if unsafe { PostMessageW(window, WM_CLOSE, 0, 0) } == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while host_window() == Some(window) {
            ensure!(Instant::now() < deadline, tr::shortcut_failed());
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    Ok(())
}

fn show_tasker() -> io::Result<()> {
    let mut window = null_mut();
    unsafe {
        loop {
            window = FindWindowExW(null_mut(), window, null(), w!("Tasker"));
            if window.is_null() {
                break;
            }
            if IsWindowVisible(window) != 0 && same_program(window) {
                if IsIconic(window) != 0 {
                    ShowWindowAsync(window, SW_RESTORE);
                }
                SetForegroundWindow(window);
                return Ok(());
            }
        }
    }
    let child = Command::new(std::env::current_exe()?).spawn()?;
    // Avoid launching a second copy while GPUI is still opening its first window.
    use std::os::windows::io::AsRawHandle;
    unsafe { WaitForInputIdle(child.as_raw_handle(), 5000) };
    Ok(())
}

fn show_native_manager() -> io::Result<()> {
    let mut path = vec![0u16; 32768];
    let len = unsafe { GetSystemDirectoryW(path.as_mut_ptr(), path.len() as u32) } as usize;
    if len == 0 || len >= path.len() {
        return Err(io::Error::last_os_error());
    }
    let dir = PathBuf::from(OsString::from_wide(&path[..len]));
    Command::new(dir.join("Taskmgr.exe")).spawn()?;
    Ok(())
}

fn launch(native: bool) {
    if OPENING.swap(true, Ordering::AcqRel) {
        return;
    }
    // Never block the shortcut's message pump on process or disk I/O.
    if std::thread::Builder::new()
        .spawn(move || {
            let result = if native {
                show_native_manager()
            } else {
                show_tasker()
            };
            OPENING.store(false, Ordering::Release);
            if let Err(error) = result {
                unsafe {
                    MessageBoxW(
                        null_mut(),
                        wide(&error.to_string()).as_ptr(),
                        w!("Tasker"),
                        MB_ICONERROR,
                    );
                }
            }
        })
        .is_err()
    {
        OPENING.store(false, Ordering::Release);
    }
}

fn notify(window: HWND, action: u32) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: TRAY,
        ..Default::default()
    };
    unsafe {
        data.hIcon = LoadIconW(GetModuleHandleW(null()), std::ptr::without_provenance(1));
        if data.hIcon.is_null() {
            data.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let tip = wide("Tasker · Ctrl+Shift+Esc");
        data.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(action, &data) != 0
    }
}

fn menu(window: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, 1, wide(tr::shortcut_open()).as_ptr());
        AppendMenuW(menu, MF_STRING, 2, wide(tr::shortcut_native()).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, 3, wide(tr::shortcut_disable()).as_ptr());
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor);
        SetForegroundWindow(window);
        let choice = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            0,
            window,
            null(),
        );
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match choice {
            1 => launch(false),
            2 => launch(true),
            3 => {
                let result = std::env::current_exe()
                    .map_err(anyhow::Error::from)
                    .and_then(|path| remove(&user(), &command(&path)?));
                if let Err(err) = result {
                    MessageBoxW(
                        window,
                        wide(&err.to_string()).as_ptr(),
                        w!("Tasker"),
                        MB_ICONERROR,
                    );
                }
                PostQuitMessage(0);
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    match message {
        WM_HOTKEY if wp == input::ID as usize => launch(false),
        OPEN => launch(false),
        TRAY => match lp as u32 {
            WM_LBUTTONUP | NIN_SELECT => launch(false),
            WM_RBUTTONUP | WM_CONTEXTMENU => menu(window),
            _ => {}
        },
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        WM_ENDSESSION if wp != 0 => unsafe { PostQuitMessage(0) },
        msg if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            if !notify(window, NIM_ADD) {
                unsafe { PostQuitMessage(0) };
            }
        }
        _ => return unsafe { DefWindowProcW(window, message, wp, lp) },
    }
    0
}

struct Tray(HWND);
impl Drop for Tray {
    fn drop(&mut self) {
        notify(self.0, NIM_DELETE);
        unsafe { DestroyWindow(self.0) };
    }
}

pub(super) fn run() -> Result<()> {
    unsafe {
        let _instance = Handle::new(CreateMutexW(
            null(),
            0,
            w!("Local\\org.tasker.Tasker.ShortcutHost"),
        ))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(window_proc),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error().into());
        }
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS,
            null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let _tray = Tray(window);
        // Explorer can still be initializing when Windows starts login apps.
        let deadline = Instant::now() + Duration::from_secs(4);
        while !notify(window, NIM_ADD) {
            ensure!(Instant::now() < deadline, tr::shortcut_failed());
            std::thread::sleep(Duration::from_millis(150));
        }
        if !registered(&user(), &command(&std::env::current_exe()?)?)? {
            return Ok(());
        }
        let _binding = input::Binding::install(window)?;
        ensure!(SetWindowTextW(window, READY) != 0, tr::shortcut_failed());
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => return Err(io::Error::last_os_error().into()),
                0 => break,
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
        Ok(())
    }
}
