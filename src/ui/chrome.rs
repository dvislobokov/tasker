//! Window chrome shares the sidebar and page backgrounds, with no second app title.
use super::*;

impl Tasker {
    pub(super) fn custom_frame(&self, window: &Window) -> bool {
        #[cfg(target_os = "linux")]
        let supported = matches!(window.window_decorations(), Decorations::Client { .. });
        #[cfg(not(target_os = "linux"))]
        let supported = true;
        supported && !window.is_fullscreen()
    }
}

impl Layout {
    pub(super) fn heading_row(&self) -> Div {
        let short = self.height < 650.;
        let height = match (self.custom_frame, short) {
            (true, false) => 92.,
            (true, true) => 80.,
            (false, false) => 80.,
            (false, true) => 64.,
        };
        row()
            .h(px(height))
            .flex_shrink_0()
            .when(self.custom_frame, |d| {
                d.pt(px(if short { 28. } else { 22. }))
            })
    }
}

pub(super) fn controls(window: &Window, _cx: &mut Context<Tasker>) -> Div {
    let drag = div()
        .flex_1()
        .h_full()
        .window_control_area(WindowControlArea::Drag);
    #[cfg(target_os = "linux")]
    let drag = drag
        .on_mouse_down(
            MouseButton::Left,
            _cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                if ev.click_count == 2 {
                    this.title_press = None;
                    window.zoom_window();
                } else {
                    this.title_press = Some(ev.position);
                }
            }),
        )
        .on_mouse_down(MouseButton::Right, |ev, window, _| {
            window.show_window_menu(ev.position)
        });
    #[cfg(target_os = "macos")]
    let drag = drag.on_mouse_down(MouseButton::Left, |event, window, _| {
        if event.click_count == 2 {
            window.zoom_window();
        } else {
            window.start_window_move();
        }
    });
    let tools = row()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .h(px(32.))
        .child(drag);
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        tools
    }
    #[cfg(not(target_os = "macos"))]
    {
        let maximized = window.is_maximized();
        tools
            .child(control("minimize", WindowControlArea::Min, "minus"))
            .child(control(
                "maximize",
                WindowControlArea::Max,
                if maximized { "copy" } else { "square" },
            ))
            .child(control("close-window", WindowControlArea::Close, "x"))
    }
}

#[cfg(not(target_os = "macos"))]
fn control(id: &'static str, area: WindowControlArea, glyph: &'static str) -> Stateful<Div> {
    let closing = area == WindowControlArea::Close;
    let size = if closing { 17. } else { 14. };
    let control = row()
        .id(id)
        .group(id)
        .h_full()
        .w(px(if cfg!(windows) { 46. } else { 38. }))
        .justify_center()
        .when(cfg!(windows), |d| {
            d.hover(move |d| d.bg((if closing { CLOSE_HOVER } else { CONTROL_HOVER }).rgb()))
        })
        .child(
            row()
                .justify_center()
                .size(px(25.))
                .rounded_full()
                .when(cfg!(target_os = "linux"), |d| {
                    d.group_hover(id, move |d| {
                        d.bg((if closing { CLOSE_HOVER } else { CONTROL_HOVER }).rgb())
                    })
                })
                .child(icon(glyph, size, SECOND).when(closing, |i| {
                    i.group_hover(id, |i| i.text_color(ON_SOLID.rgb()))
                })),
        );
    // On Windows GPUI forwards non-client input to the OS, including Snap Layouts.
    #[cfg(windows)]
    return control.window_control_area(area);
    #[cfg(not(windows))]
    control.on_click(move |_, window, cx| {
        cx.stop_propagation();
        match area {
            WindowControlArea::Min => window.minimize_window(),
            WindowControlArea::Max => window.zoom_window(),
            WindowControlArea::Close => window.remove_window(),
            WindowControlArea::Drag => {}
        }
    })
}

#[cfg(target_os = "linux")]
pub(super) fn track_title_drag(root: Div, cx: &mut Context<Tasker>) -> Div {
    // Starting the compositor move on button down can consume the second click.
    // Use the original press only after the pointer has actually started moving.
    root.on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, _| {
        let Some(start) = this.title_press else {
            return;
        };
        if ev.pressed_button != Some(MouseButton::Left) {
            this.title_press = None;
        } else if (ev.position.x - start.x).abs() >= px(3.)
            || (ev.position.y - start.y).abs() >= px(3.)
        {
            this.title_press = None;
            window.start_window_move();
        }
    }))
    .on_mouse_up(
        MouseButton::Left,
        cx.listener(|this, _, _, _| this.title_press = None),
    )
    .on_mouse_up_out(
        MouseButton::Left,
        cx.listener(|this, _, _, _| this.title_press = None),
    )
}

#[cfg(target_os = "linux")]
pub(super) fn resize_handles(mut root: Div, window: &Window) -> Div {
    use ResizeEdge::*;
    let (left, top, right, bottom) = match window.window_decorations() {
        Decorations::Client { tiling } => {
            (!tiling.left, !tiling.top, !tiling.right, !tiling.bottom)
        }
        Decorations::Server => (true, true, true, true),
    };
    for (enabled, edge, cursor, handle) in [
        (
            left,
            Left,
            CursorStyle::ResizeLeftRight,
            div().left_0().top_0().bottom_0().w(px(4.)),
        ),
        (
            right,
            Right,
            CursorStyle::ResizeLeftRight,
            div().right_0().top_0().bottom_0().w(px(4.)),
        ),
        (
            top,
            Top,
            CursorStyle::ResizeUpDown,
            div().left_0().right_0().top_0().h(px(4.)),
        ),
        (
            bottom,
            Bottom,
            CursorStyle::ResizeUpDown,
            div().left_0().right_0().bottom_0().h(px(4.)),
        ),
        (
            left && top,
            TopLeft,
            CursorStyle::ResizeUpLeftDownRight,
            div().left_0().top_0().size(px(8.)),
        ),
        (
            right && top,
            TopRight,
            CursorStyle::ResizeUpRightDownLeft,
            div().right_0().top_0().size(px(8.)),
        ),
        (
            left && bottom,
            BottomLeft,
            CursorStyle::ResizeUpRightDownLeft,
            div().left_0().bottom_0().size(px(8.)),
        ),
        (
            right && bottom,
            BottomRight,
            CursorStyle::ResizeUpLeftDownRight,
            div().right_0().bottom_0().size(px(8.)),
        ),
    ] {
        if enabled {
            root = root.child(handle.absolute().occlude().cursor(cursor).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    cx.stop_propagation();
                    window.start_window_resize(edge);
                },
            ));
        }
    }
    root
}
