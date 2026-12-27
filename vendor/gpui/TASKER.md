# GPUI in Tasker

Tasker uses GPUI 0.2.2 from crates.io, upstream revision `69e2130295c2649963eb639fc70b4f2ee8ea1624` of [zed-industries/zed](https://github.com/zed-industries/zed). GPUI is licensed under Apache-2.0. The source distribution includes the original license in `LICENSE-APACHE`.

Tasker carries the following changes to this release.

- `src/platform/linux/x11/window.rs` permits client-side controls on opaque X11 windows when the desktop has no composited shadows. Transparent windows still require the original compositor checks.
- `src/platform/mac/window.rs` forwards a titlebar mouse-down to AppKit's window drag operation. Other clicks remain in GPUI.
- `src/platform/windows/events.rs` routes left-button input on a custom non-client frame to Windows before focus handling can consume it. This preserves dragging, double-click zoom and the three window controls.
- `src/platform.rs`, `src/window.rs` and the Windows backend use the coordinates in each native hit test, even before a mouse move. The test window stores the updated callback. The macOS, X11 and Wayland backends use the default empty handler.
- `src/taffy.rs` specifies the `f32` type for two grid sizing constants to avoid depending on the compiler's numeric fallback.

The application requests these behaviors from `src/ui/chrome.rs`. When upgrading, check upstream support first and retest dragging, resizing and closing on the affected platforms.
