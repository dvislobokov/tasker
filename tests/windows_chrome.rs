//! Opt-in desktop regression test. Sends messages only to the Tasker instance it starts.
#![cfg(all(windows, feature = "desktop"))]

use std::process::{Child, Command};
use std::ptr::null_mut;
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::Gdi::ClientToScreen,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

struct Preview {
    child: Child,
    hwnd: HWND,
}

fn eventually(mut condition: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

impl Preview {
    fn owns(&self, hwnd: HWND) -> bool {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        pid == self.child.id()
    }

    fn launch() -> Self {
        unsafe extern "system" fn find(hwnd: HWND, context: LPARAM) -> i32 {
            // EnumWindows calls synchronously while the Preview is alive.
            let preview = unsafe { &mut *(context as *mut Preview) };
            if preview.owns(hwnd) && unsafe { IsWindowVisible(hwnd) } != 0 {
                preview.hwnd = hwnd;
                return 0;
            }
            1
        }
        let config = std::env::temp_dir().join(format!("tasker-frame-{}", std::process::id()));
        let mut preview = Self {
            child: Command::new(env!("CARGO_BIN_EXE_tasker"))
                .env("APPDATA", &config)
                .env("LOCALAPPDATA", &config)
                .spawn()
                .expect("launch Tasker"),
            hwnd: null_mut(),
        };
        assert!(
            eventually(|| {
                unsafe { EnumWindows(Some(find), (&mut preview as *mut Preview) as LPARAM) };
                !preview.hwnd.is_null()
            }),
            "Tasker did not create a visible window"
        );
        preview
    }

    fn point(&self, from_right: Option<i32>, y: i32) -> LPARAM {
        assert!(self.owns(self.hwnd));
        let scale = unsafe { GetDpiForWindow(self.hwnd) } as f64 / 96.;
        let mut rect = RECT::default();
        assert_ne!(unsafe { GetClientRect(self.hwnd, &mut rect) }, 0);
        let mut position = POINT {
            x: from_right.map_or(rect.right / 2, |x| {
                rect.right - (x as f64 * scale).round() as i32
            }),
            y: (y as f64 * scale).round() as i32,
        };
        assert_ne!(unsafe { ClientToScreen(self.hwnd, &mut position) }, 0);
        ((position.x as u16 as u32) | ((position.y as u16 as u32) << 16)) as LPARAM
    }

    fn hit(&self, position: LPARAM) -> u32 {
        assert!(self.owns(self.hwnd));
        let mut result = 0;
        let sent = unsafe {
            SendMessageTimeoutW(
                self.hwnd,
                WM_NCHITTEST,
                0,
                position,
                SMTO_ABORTIFHUNG,
                1000,
                &mut result,
            )
        };
        assert_ne!(sent, 0, "WM_NCHITTEST timed out");
        result as u32
    }

    fn post(&self, message: u32, code: u32, position: LPARAM) {
        assert!(self.owns(self.hwnd));
        assert_ne!(
            unsafe { PostMessageW(self.hwnd, message, code as usize, position) },
            0
        );
    }

    fn click(&self, from_right: i32, expected: u32) {
        let position = self.point(Some(from_right), 16);
        assert!(eventually(|| self.hit(position) == expected));
        self.post(WM_NCLBUTTONDOWN, expected, position);
        self.post(WM_NCLBUTTONUP, expected, position);
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() && self.owns(self.hwnd) {
            unsafe {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            }
            eventually(|| self.child.try_wait().ok().flatten().is_some());
        }
    }
}

#[test]
#[ignore = "opens a temporary Tasker window on an interactive Windows desktop"]
fn titlebar_uses_requested_point_without_prior_mouse_move() {
    // This test runs on a dedicated test thread. Use physical screen coordinates.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let mut preview = Preview::launch();
    assert!(eventually(
        || preview.hit(preview.point(None, 16)) == HTCAPTION
    ));
    for (offset, code) in [(115, HTMINBUTTON), (69, HTMAXBUTTON), (23, HTCLOSE)] {
        assert_eq!(preview.hit(preview.point(Some(offset), 16)), code);
    }
    assert_eq!(preview.hit(preview.point(None, 210)), HTCLIENT);

    let hwnd = preview.hwnd;
    let zoomed = || unsafe { IsZoomed(hwnd) != 0 };
    let initial = zoomed();
    preview.post(WM_NCLBUTTONDBLCLK, HTCAPTION, preview.point(None, 16));
    assert!(eventually(|| zoomed() != initial));
    preview.click(69, HTMAXBUTTON);
    assert!(eventually(|| zoomed() == initial));
    preview.click(115, HTMINBUTTON);
    assert!(eventually(|| unsafe { IsIconic(hwnd) != 0 }));
    preview.post(WM_SYSCOMMAND, SC_RESTORE, 0);
    assert!(eventually(|| unsafe { IsIconic(hwnd) == 0 }));
    preview.click(23, HTCLOSE);
    assert!(eventually(|| preview.child.try_wait().unwrap().is_some()));
    assert!(preview.child.wait().unwrap().success());
}
