//! Recognize just Ctrl+Shift+Esc on the normal interactive desktop.
//! The callback never records text or invokes an app. It queues a fixed action
//! on the tray thread and immediately forwards every unrelated key.
use std::cell::Cell;
use std::io;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, HWND, LPARAM, LRESULT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
            UnregisterHotKey, VK_CONTROL, VK_ESCAPE, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
        },
        WindowsAndMessaging::{
            CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, PostMessageW, SetWindowsHookExW,
            UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
        },
    },
};

pub(super) const ID: i32 = 1;

thread_local! {
    static TRAY: Cell<HWND> = const { Cell::new(null_mut()) };
    static HANDLED: Cell<bool> = const { Cell::new(false) };
}

fn exact_chord(ctrl: bool, shift: bool, alt: bool, win: bool) -> bool {
    ctrl && shift && !alt && !win
}

fn escape(message: u32, handled: &Cell<bool>, request: impl FnOnce() -> bool) -> bool {
    match message {
        WM_KEYUP | WM_SYSKEYUP => handled.replace(false),
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if !handled.get() {
                handled.set(request());
            }
            handled.get()
        }
        _ => false,
    }
}

unsafe extern "system" fn shortcut(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && data != 0
        && unsafe { (*(data as *const KBDLLHOOKSTRUCT)).vkCode } == u32::from(VK_ESCAPE)
        && HANDLED.with(|held| {
            escape(message as u32, held, || {
                let down = |key| unsafe { GetAsyncKeyState(i32::from(key)) < 0 };
                exact_chord(
                    down(VK_CONTROL),
                    down(VK_SHIFT),
                    down(VK_MENU),
                    down(VK_LWIN) || down(VK_RWIN),
                ) && TRAY.with(|window| {
                    !window.get().is_null()
                        && unsafe { PostMessageW(window.get(), super::host::OPEN, 0, 0) } != 0
                })
            })
        })
    {
        return 1;
    }
    unsafe { CallNextHookEx(null_mut(), code, message, data) }
}

pub(super) struct Binding {
    window: HWND,
    hook: HHOOK,
}

impl Binding {
    pub(super) fn install(window: HWND) -> io::Result<Self> {
        unsafe {
            let modifiers = MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT;
            if RegisterHotKey(window, ID, modifiers, u32::from(VK_ESCAPE)) != 0 {
                return Ok(Self {
                    window,
                    hook: null_mut(),
                });
            }
            let err = io::Error::last_os_error();
            // The Windows desktop normally owns this shortcut (error 1409).
            if err.raw_os_error() != Some(ERROR_HOTKEY_ALREADY_REGISTERED as i32) {
                return Err(err);
            }
            let hook =
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(shortcut), GetModuleHandleW(null()), 0);
            if hook.is_null() {
                return Err(io::Error::last_os_error());
            }
            TRAY.with(|cell| cell.set(window));
            Ok(Self { window, hook })
        }
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        unsafe {
            if self.hook.is_null() {
                UnregisterHotKey(self.window, ID);
            } else {
                TRAY.with(|cell| cell.set(null_mut()));
                UnhookWindowsHookEx(self.hook);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_requested_chord_matches() {
        for mask in 0..16 {
            assert_eq!(
                exact_chord(mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0),
                mask == 3
            );
        }
    }

    #[test]
    fn repeats_open_once_and_a_failed_post_leaves_windows_in_control() {
        let held = Cell::new(false);
        assert!(!escape(WM_KEYDOWN, &held, || false));
        assert!(!escape(WM_KEYUP, &held, || unreachable!()));
        assert!(escape(WM_KEYDOWN, &held, || true));
        assert!(escape(WM_KEYDOWN, &held, || panic!("duplicate window")));
        assert!(escape(WM_KEYUP, &held, || unreachable!()));
        assert!(!held.get());
        assert!(escape(WM_KEYDOWN, &held, || true));
    }
}
