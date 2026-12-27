use gpui::{prelude::*, *};
use tasker::data::{Level, ServiceState};
use tasker::monitor::app_identity;

pub const WHITE: u32 = 0xffffff;
pub const INK: u32 = 0x171d29;
pub const SECOND: u32 = 0x485366;
pub const MUTED: u32 = 0x5c687b;
pub const LINE: u32 = 0xe6e9ef;
pub const EDGE: u32 = 0xdce1e8;
pub const RAIL: u32 = 0xf6f7f9;
pub const HOVER: u32 = 0xeff2f6;
pub const SELECT: u32 = 0xe9f0ff;
pub const ACCENT: u32 = 0x2058d5;
pub const CURVE: u32 = 0x3677f4;
pub const OK: u32 = 0x16875a;
pub const WARN: u32 = 0xb4760d;
pub const RED: u32 = 0xbe3544;

pub struct Tip(pub &'static str);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x253044))
            .text_color(rgb(WHITE))
            .text_size(px(12.))
            .font_family("Inter")
            .line_height(px(18.))
            .rounded(px(6.))
            .shadow_md()
            .px(px(9.))
            .py(px(5.))
            .child(self.0)
    }
}

pub fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
pub fn col() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}
pub fn spacer() -> Div {
    div().flex_1().min_w_0()
}
pub fn label(text: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .min_w_0()
        .text_size(px(size))
        .text_color(rgb(color))
        .whitespace_nowrap()
        .overflow_hidden()
        .child(text.into())
}
pub fn hint(text: impl Into<SharedString>) -> Div {
    label(text, 12., MUTED)
}
pub fn heading(text: impl Into<SharedString>) -> Div {
    label(text, 16., INK).font_weight(FontWeight::MEDIUM)
}
pub fn icon(name: &'static str, size: f32, color: u32) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_shrink_0()
        .text_color(rgb(color))
}
pub fn logo(name: &str, size: f32) -> Div {
    row()
        .justify_center()
        .size(px(size))
        .flex_shrink_0()
        .child(img(SharedString::from(format!("apps/{name}.png"))).size(px(size)))
}
pub fn app_icon(binary: &str, size: f32) -> Div {
    if let Some((_, key)) = app_identity(binary) {
        return logo(key, size);
    }
    let lower = binary.to_lowercase();
    let glyph = match lower.as_str() {
        "explorer.exe" | "nautilus" | "dolphin" => "folder",
        "powershell.exe" | "windowsterminal.exe" | "cmd.exe" | "bash" | "zsh" | "sshd" | "ssh" => {
            "terminal"
        }
        "svchost.exe" | "services.exe" | "systemd" | "launchd" => "cog",
        "taskmgr.exe" | "system" | "gnome-shell" | "dwm.exe" => "monitor",
        "rustrover64.exe" | "rustrover" | "cargo.exe" | "cargo" | "devenv.exe" => "code-xml",
        "audiodg.exe" | "pipewire" => "volume-2",
        "spoolsv.exe" | "cups" => "printer",
        "lsass.exe" | "msmpeng.exe" => "shield",
        _ if lower.contains("network") || lower.contains("dns") => "network",
        _ if lower.contains("service") || lower.contains("host") || lower.contains("daemon") => {
            "component"
        }
        _ => "app-window",
    };
    row()
        .size(px(size))
        .flex_shrink_0()
        .justify_center()
        .child(icon(glyph, size - 2., MUTED))
}
pub fn dot(color: u32) -> Div {
    div()
        .size(px(6.))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color))
}
pub fn vline(height: f32) -> Div {
    div().w(px(1.)).h(px(height)).bg(rgb(LINE)).flex_shrink_0()
}
pub fn line() -> Div {
    div().h(px(1.)).w_full().bg(rgb(LINE)).flex_shrink_0()
}
pub fn keys(text: &'static str) -> Div {
    row()
        .flex_shrink_0()
        .h(px(21.))
        .px(px(5.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(LINE))
        .bg(rgb(RAIL))
        .child(hint(text))
}
pub fn toolbar() -> Div {
    row().h(px(48.)).pb(px(12.)).gap(px(4.)).flex_shrink_0()
}
pub fn table_header() -> Div {
    row()
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .bg(rgb(RAIL))
        .rounded_t(px(8.))
        .border_b_1()
        .border_color(rgb(LINE))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(SECOND))
}
pub fn table_row(height: f32, selected: bool) -> Div {
    row()
        .h(px(height))
        .w_full()
        .flex_shrink_0()
        .border_b_1()
        .border_color(rgb(LINE))
        .bg(rgb(if selected { SELECT } else { WHITE }))
        .hover(move |d| d.bg(rgb(if selected { 0xe0ebff } else { 0xf6f9fd })))
}
pub fn cell(width: f32, right: bool) -> Div {
    row()
        .flex_shrink_0()
        .w(px(width))
        .h_full()
        .overflow_hidden()
        .px(px(12.))
        .when(right, |d| d.justify_end())
}
pub fn grow_cell() -> Div {
    row().h_full().flex_1().overflow_hidden().px(px(12.))
}
pub fn status(state: ServiceState) -> Div {
    let color = match state {
        ServiceState::Running => OK,
        ServiceState::Stopped => 0x919cae,
        ServiceState::Failed => RED,
        _ => WARN,
    };
    row()
        .gap(px(8.))
        .child(dot(color))
        .child(label(state.label(), 12., SECOND))
}
pub fn level_color(level: Level) -> u32 {
    match level {
        Level::Error => RED,
        Level::Warn => WARN,
        Level::Info => 0x8297bd,
    }
}
pub fn toggle(on: bool) -> Div {
    row()
        .flex_shrink_0()
        .h(px(20.))
        .w(px(36.))
        .px(px(2.))
        .bg(rgb(if on { ACCENT } else { 0xc1cad7 }))
        .rounded_full()
        .when(on, |d| d.justify_end())
        .child(div().size(px(16.)).rounded_full().bg(rgb(WHITE)))
}
pub fn checkbox(on: bool) -> Div {
    row()
        .justify_center()
        .size(px(16.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(if on { ACCENT } else { EDGE }))
        .bg(rgb(if on { ACCENT } else { WHITE }))
        .when(on, |d| d.child(icon("check", 13., WHITE)))
}
pub fn bar(width: f32, height: f32, ratio: f64, color: u32) -> Div {
    div()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .bg(rgb(0xecf0f7))
        .rounded(px(2.))
        .child(
            div()
                .h_full()
                .w(relative(ratio.clamp(0., 1.) as f32))
                .rounded(px(2.))
                .bg(rgb(color)),
        )
}
pub fn empty(
    icon_name: &'static str,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    col()
        .items_center()
        .justify_center()
        .flex_1()
        .p(px(22.))
        .gap(px(10.))
        .child(icon(icon_name, 28., MUTED))
        .child(heading(title))
        .child(
            div()
                .text_center()
                .max_w(px(460.))
                .text_size(px(13.))
                .text_color(rgb(MUTED))
                .child(description.into()),
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Normal,
    Primary,
    Delete,
    Danger,
    Link,
}
pub fn button(glyph: &'static str, title: &'static str, tone: Tone) -> Div {
    let (fg, bg, border, hover) = match tone {
        Tone::Primary => (WHITE, ACCENT, ACCENT, 0x184abe),
        Tone::Delete => (WHITE, RED, RED, 0xaa2e3e),
        Tone::Normal => (INK, WHITE, EDGE, RAIL),
        Tone::Danger => (RED, WHITE, EDGE, 0xfff0f2),
        Tone::Link => (ACCENT, WHITE, WHITE, 0xeaf0ff),
        Tone::Plain => (SECOND, WHITE, WHITE, HOVER),
    };
    let mut d = row()
        .justify_center()
        .flex_shrink_0()
        .gap(px(8.))
        .h(px(36.))
        .rounded(px(8.))
        .text_size(px(13.))
        .when(title.is_empty(), |d| d.w(px(36.)))
        .when(!title.is_empty(), |d| {
            d.px(px(if matches!(tone, Tone::Plain | Tone::Link) {
                8.
            } else {
                12.
            }))
        })
        .when(!matches!(tone, Tone::Plain | Tone::Link), |d| {
            d.bg(rgb(bg)).border_1().border_color(rgb(border))
        })
        .when(matches!(tone, Tone::Primary | Tone::Delete), |d| {
            d.font_weight(FontWeight::MEDIUM)
        })
        .hover(move |d| d.bg(rgb(hover)));
    if !glyph.is_empty() {
        d = d.child(icon(glyph, 16., fg));
    }
    if !title.is_empty() {
        d = d.child(label(title, 13., fg));
    }
    d
}
pub fn info_row(name: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    row()
        .gap(px(12.))
        .justify_between()
        .h(px(40.))
        .flex_shrink_0()
        .border_b_1()
        .border_color(rgb(LINE))
        .child(label(name, 13., MUTED).flex_shrink_0())
        .child(label(value, 13., INK))
}

/// Truncate after flex layout. A flex child's initial intrinsic width can be zero.
pub fn clipped(text: impl Into<SharedString>, font_size: f32, color: u32) -> Div {
    let text = text.into();
    div().w_full().h(px(20.)).min_w_0().overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                if bounds.size.width <= px(1.) || text.is_empty() {
                    return;
                }
                let style = window.text_style();
                let font = style.font();
                let mut runs = vec![TextRun {
                    len: text.len(),
                    font: font.clone(),
                    color: rgb(color).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }];
                let size = px(font_size);
                let shortened = cx.text_system().line_wrapper(font, size).truncate_line(
                    text,
                    bounds.size.width,
                    "…",
                    &mut runs,
                );
                let line = window
                    .text_system()
                    .shape_line(shortened, size, &runs, None);
                let _ = line.paint(bounds.origin, bounds.size.height, window, cx);
            },
        )
        .size_full(),
    )
}
