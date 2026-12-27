//! Tasker has one GPUI window. Resolve colors on its UI thread, including deferred
//! list, text and canvas painting. Workers only handle the persisted preference.
use gpui::{Rgba, Window, WindowAppearance, rgb, rgba};
use std::cell::Cell;
use tasker::prefs::ThemeMode;

thread_local! {
    static DARK: Cell<bool> = const { Cell::new(false) };
}

pub(super) const MODES: [ThemeMode; 3] = [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark];

pub(super) fn adjacent(mode: ThemeMode, forward: bool) -> ThemeMode {
    let index = MODES.iter().position(|m| *m == mode).unwrap();
    let offset = if forward { 1 } else { MODES.len() - 1 };
    MODES[(index + offset) % MODES.len()]
}

fn resolve(mode: ThemeMode, appearance: WindowAppearance) -> bool {
    match mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

pub(super) fn apply(mode: ThemeMode, window: &mut Window) -> bool {
    let next = resolve(mode, window.appearance());
    if DARK.replace(next) == next {
        return false;
    }
    window.refresh();
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Swatch(u32, u32);

impl Swatch {
    pub(super) fn at(self, dark: bool) -> Rgba {
        rgb(if dark { self.1 } else { self.0 })
    }

    pub(super) fn rgb(self) -> Rgba {
        self.at(DARK.get())
    }

    pub(super) fn alpha(self, alpha: u8) -> Rgba {
        let color = if DARK.get() { self.1 } else { self.0 };
        rgba((color << 8) | u32::from(alpha))
    }
}

pub(super) fn scrim() -> Rgba {
    rgba(if DARK.get() { 0x02060d91 } else { 0x101c343e })
}

pub(super) fn is_dark() -> bool {
    DARK.get()
}

// Each pair is (light, dark). Keep foreground accents distinct from solid fills.
pub(super) const SURFACE: Swatch = Swatch(0xffffff, 0x171b22);
pub(super) const PANEL: Swatch = Swatch(0xffffff, 0x20262f);
pub(super) const RAIL: Swatch = Swatch(0xf6f7f9, 0x11151c);
pub(super) const INK: Swatch = Swatch(0x171d29, 0xeff3fa);
pub(super) const SECOND: Swatch = Swatch(0x485366, 0xc3cddc);
pub(super) const MUTED: Swatch = Swatch(0x5c687b, 0xa2b1c6);
pub(super) const LINE: Swatch = Swatch(0xe6e9ef, 0x2d3542);
pub(super) const EDGE: Swatch = Swatch(0xdce1e8, 0x404c60);
pub(super) const HOVER: Swatch = Swatch(0xeff2f6, 0x2a3444);
pub(super) const ROW_HOVER: Swatch = Swatch(0xf6f9fd, 0x202936);
pub(super) const SELECT: Swatch = Swatch(0xe9f0ff, 0x1b3558);
pub(super) const SELECT_HOVER: Swatch = Swatch(0xe0ebff, 0x223e63);
pub(super) const ACCENT: Swatch = Swatch(0x2058d5, 0x92beff);
pub(super) const OK: Swatch = Swatch(0x11764e, 0x60d6a5);
pub(super) const WARN: Swatch = Swatch(0x955c00, 0xf3bd64);
pub(super) const RED: Swatch = Swatch(0xbe3544, 0xff8e9b);
pub(super) const IDLE: Swatch = Swatch(0x919cae, 0x8997ad);
pub(super) const INFO: Swatch = Swatch(0x8297bd, 0x94afd8);

pub(super) const ON_SOLID: Swatch = Swatch(0xffffff, 0xffffff);
pub(super) const LOGO_BACKING: Swatch = Swatch(0xffffff, 0xdbe4f3);
pub(super) const PRIMARY: Swatch = Swatch(0x2058d5, 0x2d63ce);
pub(super) const PRIMARY_HOVER: Swatch = Swatch(0x184abe, 0x346edc);
pub(super) const DESTRUCTIVE: Swatch = Swatch(0xbe3544, 0xc03448);
pub(super) const DELETE_HOVER: Swatch = Swatch(0xaa2e3e, 0xac2d40);
pub(super) const DANGER_HOVER: Swatch = Swatch(0xfff0f2, 0x482832);
pub(super) const LINK_HOVER: Swatch = Swatch(0xeaf0ff, 0x233d61);
pub(super) const SWITCH_OFF: Swatch = Swatch(0xc1cad7, 0x55647a);
pub(super) const TEXT_SELECTION: Swatch = Swatch(0xd6e5ff, 0x294e80);
pub(super) const NAV_INK: Swatch = Swatch(0x1d53cb, 0xa0c7ff);
pub(super) const NAV_SELECTED: Swatch = Swatch(0xe4edff, 0x1d3659);
pub(super) const NAV_HOVER: Swatch = Swatch(0xeef1f4, 0x202936);
#[cfg(not(target_os = "macos"))]
pub(super) const CONTROL_HOVER: Swatch = Swatch(0xe9edf2, 0x303b4b);
#[cfg(not(target_os = "macos"))]
pub(super) const CLOSE_HOVER: Swatch = Swatch(0xc42b1c, 0xc42b1c);
pub(super) const TAB_ACTIVE: Swatch = Swatch(0xedf0f4, 0x2a3546);
pub(super) const BADGE: Swatch = Swatch(0xedf1f7, 0x2a3443);
pub(super) const BADGE_SELECTED: Swatch = Swatch(0xd7e6ff, 0x2a4b77);
pub(super) const TREE_LINE: Swatch = Swatch(0xcdd6e4, 0x45536a);
pub(super) const SCROLL: Swatch = Swatch(0xd7dfe9, 0x414f63);
pub(super) const SCROLL_HOVER: Swatch = Swatch(0x9caabe, 0x7185a3);
pub(super) const TOOLTIP: Swatch = Swatch(0x253044, 0x384459);
pub(super) const TOAST: Swatch = Swatch(0x222b39, 0x35435b);
pub(super) const TOAST_ERROR: Swatch = Swatch(0x9f3242, 0x9f3242);

pub(super) const CURVE: Swatch = Swatch(0x3677f4, 0x6da6ff);
pub(super) const WRITE_CURVE: Swatch = Swatch(0x0b947e, 0x47d2bd);
pub(super) const WRITE_INK: Swatch = Swatch(0x087d69, 0x65dac5);
pub(super) const COMPARE_CURVE: Swatch = Swatch(0x889fc5, 0x8c9fbf);
pub(super) const GRID: Swatch = Swatch(0xe1e7f2, 0x364459);
pub(super) const CROSSHAIR: Swatch = Swatch(0x9db5e0, 0x6c87b1);
pub(super) const PERIOD_TRACK: Swatch = Swatch(0xf1f3f6, 0x10151d);
pub(super) const PERIOD_HOVER: Swatch = Swatch(0xe7ebf1, 0x242e3f);
pub(super) const BAR_TRACK: Swatch = Swatch(0xecf0f7, 0x2f3b4e);
pub(super) const BAR_FILL: Swatch = Swatch(0x70a1ff, 0x72a9ff);
pub(super) const BAR_INACTIVE: Swatch = Swatch(0xa4b9df, 0x7892be);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_system_follows_the_window_appearance() {
        for (appearance, dark) in [
            (WindowAppearance::Light, false),
            (WindowAppearance::VibrantLight, false),
            (WindowAppearance::Dark, true),
            (WindowAppearance::VibrantDark, true),
        ] {
            assert_eq!(resolve(ThemeMode::System, appearance), dark);
            assert!(!resolve(ThemeMode::Light, appearance));
            assert!(resolve(ThemeMode::Dark, appearance));
        }
    }

    #[test]
    fn arrow_keys_cycle_in_display_order() {
        for (index, mode) in MODES.into_iter().enumerate() {
            let next = adjacent(mode, true);
            assert_eq!(next, MODES[(index + 1) % MODES.len()]);
            assert_eq!(adjacent(next, false), mode);
        }
    }

    fn luminance(color: Rgba) -> f32 {
        fn linear(x: f32) -> f32 {
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    }

    #[test]
    fn text_remains_legible_on_both_palettes() {
        let check = |text: Swatch, background: Swatch| {
            for dark in [false, true] {
                let a = luminance(text.at(dark));
                let b = luminance(background.at(dark));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    contrast >= 4.5,
                    "{text:?} on {background:?}, dark={dark}: {contrast}"
                );
            }
        };
        for text in [INK, SECOND, MUTED, ACCENT] {
            for surface in [SURFACE, PANEL, RAIL, SELECT, SELECT_HOVER] {
                check(text, surface);
            }
        }
        for text in [OK, RED, WARN, WRITE_INK] {
            check(text, SURFACE);
        }
        for fill in [
            PRIMARY,
            PRIMARY_HOVER,
            DESTRUCTIVE,
            DELETE_HOVER,
            TOOLTIP,
            TOAST,
            TOAST_ERROR,
        ] {
            check(ON_SOLID, fill);
        }
        check(NAV_INK, NAV_SELECTED);
        check(ACCENT, BADGE_SELECTED);
        check(INK, TEXT_SELECTION);
    }
}
