use super::theme::*;
use gpui::{prelude::*, *};
use tasker::data::{Level, ServiceState};
use tasker::monitor::app_logo;

pub struct Tip(pub &'static str);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(TOOLTIP.rgb())
            .text_color(ON_SOLID.rgb())
            .text_size(px(12.))
            .font_family(tasker::i18n::current().font_family())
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
pub fn label(text: impl Into<SharedString>, size: f32, color: Swatch) -> Div {
    div()
        .min_w_0()
        .text_size(px(size))
        .text_color(color.rgb())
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
pub fn icon(name: &'static str, size: f32, color: Swatch) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_shrink_0()
        .text_color(color.rgb())
}
pub fn logo(name: &str, size: f32) -> Div {
    const DARK_LOGOS: &[&str] = include!(concat!(env!("OUT_DIR"), "/dark_logos.rs"));
    raster_icon(
        SharedString::from(format!("apps/{name}.png")),
        size,
        DARK_LOGOS.binary_search(&name).is_ok(),
    )
}
pub fn raster_icon(source: impl Into<ImageSource>, size: f32, dark_logo: bool) -> Div {
    let backing = dark_logo && is_dark();
    row()
        .justify_center()
        .size(px(size))
        .flex_shrink_0()
        .when(backing, |d| {
            d.bg(LOGO_BACKING.rgb()).rounded(px(size * 0.24))
        })
        .child(img(source).size(px(if backing { size * 0.84 } else { size })))
}
pub fn app_icon(binary: &str, size: f32) -> Div {
    if let Some(key) = app_logo(binary) {
        return logo(key, size);
    }
    generic_icon(binary, size)
}
pub fn generic_icon(binary: &str, size: f32) -> Div {
    let lower = binary.to_lowercase();
    let glyph = match lower.as_str() {
        "explorer.exe" | "nautilus" | "dolphin" => "folder",
        "cmd.exe" | "bash" | "zsh" | "sshd" | "ssh" => "terminal",
        "svchost.exe" | "services.exe" | "systemd" | "launchd" => "cog",
        "taskmgr.exe" | "system" | "gnome-shell" | "dwm.exe" => "monitor",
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
pub fn dot(color: Swatch) -> Div {
    div()
        .size(px(6.))
        .flex_shrink_0()
        .rounded_full()
        .bg(color.rgb())
}
pub fn vline(height: f32) -> Div {
    div().w(px(1.)).h(px(height)).bg(LINE.rgb()).flex_shrink_0()
}
pub fn line() -> Div {
    div().h(px(1.)).w_full().bg(LINE.rgb()).flex_shrink_0()
}
pub fn keys(text: &'static str) -> Div {
    row()
        .flex_shrink_0()
        .h(px(21.))
        .px(px(5.))
        .rounded(px(4.))
        .border_1()
        .border_color(LINE.rgb())
        .bg(RAIL.rgb())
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
        .bg(RAIL.rgb())
        .rounded_t(px(8.))
        .border_b_1()
        .border_color(LINE.rgb())
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(SECOND.rgb())
}
pub fn table_row(height: f32, selected: bool) -> Div {
    row()
        .h(px(height))
        .w_full()
        .flex_shrink_0()
        .border_b_1()
        .border_color(LINE.rgb())
        .bg((if selected { SELECT } else { SURFACE }).rgb())
        .hover(move |d| d.bg((if selected { SELECT_HOVER } else { ROW_HOVER }).rgb()))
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
        ServiceState::Stopped => IDLE,
        ServiceState::Failed => RED,
        _ => WARN,
    };
    row()
        .gap(px(8.))
        .child(dot(color))
        .child(label(state.label(), 12., SECOND))
}
pub fn level_color(level: Level) -> Swatch {
    match level {
        Level::Error => RED,
        Level::Warn => WARN,
        Level::Info => INFO,
    }
}
pub fn toggle(on: bool) -> Div {
    row()
        .flex_shrink_0()
        .h(px(20.))
        .w(px(36.))
        .px(px(2.))
        .bg((if on { PRIMARY } else { SWITCH_OFF }).rgb())
        .rounded_full()
        .when(on, |d| d.justify_end())
        .child(div().size(px(16.)).rounded_full().bg(ON_SOLID.rgb()))
}
pub fn checkbox(on: bool) -> Div {
    row()
        .justify_center()
        .size(px(16.))
        .rounded(px(4.))
        .border_1()
        .border_color((if on { PRIMARY } else { EDGE }).rgb())
        .bg((if on { PRIMARY } else { SURFACE }).rgb())
        .when(on, |d| d.child(icon("check", 13., ON_SOLID)))
}
pub fn bar(width: f32, height: f32, ratio: f64, color: Swatch) -> Div {
    div()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .bg(BAR_TRACK.rgb())
        .rounded(px(2.))
        .child(
            div()
                .h_full()
                .w(relative(ratio.clamp(0., 1.) as f32))
                .rounded(px(2.))
                .bg(color.rgb()),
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
                .text_color(MUTED.rgb())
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
        Tone::Primary => (ON_SOLID, PRIMARY, PRIMARY, PRIMARY_HOVER),
        Tone::Delete => (ON_SOLID, DESTRUCTIVE, DESTRUCTIVE, DELETE_HOVER),
        Tone::Normal => (INK, SURFACE, EDGE, RAIL),
        Tone::Danger => (RED, SURFACE, EDGE, DANGER_HOVER),
        Tone::Link => (ACCENT, SURFACE, SURFACE, LINK_HOVER),
        Tone::Plain => (SECOND, SURFACE, SURFACE, HOVER),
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
            d.bg(bg.rgb()).border_1().border_color(border.rgb())
        })
        .when(matches!(tone, Tone::Primary | Tone::Delete), |d| {
            d.font_weight(FontWeight::MEDIUM)
        })
        .hover(move |d| d.bg(hover.rgb()));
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
        .border_color(LINE.rgb())
        .child(label(name, 13., MUTED).flex_shrink_0())
        .child(label(value, 13., INK))
}

/// Truncate after flex layout. A flex child's initial intrinsic width can be zero.
pub fn clipped(text: impl Into<SharedString>, font_size: f32, color: Swatch) -> Div {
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
                    color: color.rgb().into(),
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
