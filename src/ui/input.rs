//! A single-line GPUI input. Internal offsets are UTF-8 bytes. The OS/IME uses UTF-16.
use super::theme::{ACCENT, INK, MUTED, TEXT_SELECTION};
use gpui::{prelude::*, *};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub struct Changed;
pub struct Input {
    pub focus: FocusHandle,
    pub text: String,
    pub placeholder: SharedString,
    anchor: usize,
    cursor: usize,
    composing: Option<Range<usize>>,
    layout: Option<(ShapedLine, Point<Pixels>)>,
    dragging: bool,
    offset: Pixels,
}

impl EventEmitter<Changed> for Input {}

fn byte(s: &str, utf16: usize) -> usize {
    let mut at = 0;
    for (i, c) in s.char_indices() {
        at += c.len_utf16();
        if at > utf16 {
            return i;
        }
    }
    s.len()
}

impl Input {
    pub fn new(placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            text: String::new(),
            placeholder: placeholder.into(),
            anchor: 0,
            cursor: 0,
            composing: None,
            layout: None,
            dragging: false,
            offset: px(0.),
        }
    }
    pub fn set(&mut self, text: String, cx: &mut Context<Self>) {
        self.text = text;
        self.cursor = self.text.len();
        self.anchor = self.cursor;
        self.composing = None;
        self.layout = None;
        self.offset = px(0.);
        cx.notify();
    }
    pub fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window);
        self.anchor = 0;
        self.cursor = self.text.len();
        cx.notify();
    }
    fn selection(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    fn bytes(&self, range: Range<usize>) -> Range<usize> {
        byte(&self.text, range.start)..byte(&self.text, range.end.max(range.start))
    }
    fn utf16(&self, range: Range<usize>) -> Range<usize> {
        self.text[..range.start].encode_utf16().count()
            ..self.text[..range.end].encode_utf16().count()
    }
    fn replace(
        &mut self,
        range: Option<Range<usize>>,
        s: &str,
        cx: &mut Context<Self>,
    ) -> Range<usize> {
        let target = range
            .map(|r| self.bytes(r))
            .or(self.composing.take())
            .unwrap_or_else(|| self.selection());
        let insert = s
            .chars()
            .filter(|c| !c.is_control())
            .take(8192)
            .collect::<String>();
        self.text.replace_range(target.clone(), &insert);
        self.cursor = target.start + insert.len();
        self.anchor = self.cursor;
        self.layout = None;
        cx.emit(Changed);
        cx.notify();
        target.start..self.cursor
    }
    fn index(&self, at: Point<Pixels>) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        self.layout
            .as_ref()
            .map(|(line, origin)| {
                line.closest_index_for_x(at.x - origin.x)
                    .min(self.text.len())
            })
            .unwrap_or(self.cursor)
    }
    fn key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let m = ev.keystroke.modifiers;
        let command = m.control || m.platform;
        let selected = self.selection();
        let prev = self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0);
        let next = self.text[self.cursor..]
            .graphemes(true)
            .next()
            .map(|s| self.cursor + s.len())
            .unwrap_or(self.text.len());
        match key {
            "a" if command => self.select_all(window, cx),
            "v" if command => {
                if let Some(value) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.replace(None, &value, cx);
                }
            }
            "x" | "c" if command => {
                if !selected.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.text[selected].to_owned(),
                    ));
                    if key == "x" {
                        self.replace(None, "", cx);
                    }
                }
            }
            "backspace" | "delete" => {
                if selected.is_empty() {
                    self.anchor = if key == "backspace" { prev } else { next };
                }
                self.replace(None, "", cx);
            }
            "left" | "right" | "home" | "end" => {
                self.cursor = match key {
                    "home" => 0,
                    "end" => self.text.len(),
                    "left" if command => 0,
                    "right" if command => self.text.len(),
                    "left" if !m.shift && !selected.is_empty() => selected.start,
                    "right" if !m.shift && !selected.is_empty() => selected.end,
                    "left" => prev,
                    _ => next,
                };
                if !m.shift {
                    self.anchor = self.cursor;
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl EntityInputHandler for Input {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.bytes(r);
        *actual = Some(self.utf16(range.clone()));
        Some(self.text[range].to_owned())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.utf16(self.selection()),
            reversed: self.anchor > self.cursor,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.composing.clone().map(|r| self.utf16(r))
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.composing = None;
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(r, text, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.replace(r, text, cx);
        if let Some(selected) = selection {
            let portion = &self.text[range.clone()];
            self.anchor = range.start + byte(portion, selected.start);
            self.cursor = range.start + byte(portion, selected.end);
        }
        self.composing = (!range.is_empty()).then_some(range);
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (line, origin) = self.layout.as_ref()?;
        let range = self.bytes(r);
        Some(Bounds::from_corners(
            point(origin.x + line.x_for_index(range.start), bounds.top()),
            point(origin.x + line.x_for_index(range.end), bounds.bottom()),
        ))
    }
    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.text[..self.index(at)].encode_utf16().count())
    }
}

impl Render for Input {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    this.focus.focus(window);
                    this.dragging = true;
                    this.cursor = this.index(ev.position);
                    if !ev.modifiers.shift {
                        this.anchor = this.cursor;
                    }
                    if ev.click_count > 1 {
                        this.select_all(window, cx);
                        this.dragging = false;
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if this.dragging {
                    this.cursor = this.index(ev.position);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let input = entity.read(cx);
                        let focused = input.focus.is_focused(window);
                        let empty = input.text.is_empty();
                        let text = if empty {
                            input.placeholder.clone()
                        } else {
                            input.text.clone().into()
                        };
                        let run = TextRun {
                            len: text.len(),
                            font: window.text_style().font(),
                            color: (if empty { MUTED } else { INK }).rgb().into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        // A narrow window can leave less room than a localized
                        // placeholder needs. Only shorten the hint, never editable text.
                        let line =
                            if empty && bounds.size.width > px(1.) {
                                let font = run.font.clone();
                                let mut runs = vec![run];
                                let hint = cx
                                    .text_system()
                                    .line_wrapper(font, px(13.))
                                    .truncate_line(text, bounds.size.width, "…", &mut runs);
                                window.text_system().shape_line(hint, px(13.), &runs, None)
                            } else {
                                window.text_system().shape_line(text, px(13.), &[run], None)
                            };
                        let cursor = line.x_for_index(input.cursor);
                        let width = (bounds.size.width - px(3.)).max(px(0.));
                        let offset = if empty {
                            px(0.)
                        } else {
                            input
                                .offset
                                .min(cursor)
                                .max(cursor - width)
                                .min((line.width - width).max(px(0.)))
                        };
                        let origin = point(bounds.left() - offset, bounds.top());
                        window.handle_input(
                            &input.focus,
                            ElementInputHandler::new(bounds, entity.clone()),
                            cx,
                        );
                        if focused {
                            let range = input.selection();
                            let left = origin.x + line.x_for_index(range.start);
                            let right = origin.x + line.x_for_index(range.end);
                            let color = if range.is_empty() {
                                ACCENT
                            } else {
                                TEXT_SELECTION
                            };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(left, bounds.top() + px(1.)),
                                    size((right - left).max(px(1.5)), bounds.size.height - px(2.)),
                                ),
                                color.rgb(),
                            ));
                        }
                        let _ = line.paint(origin, bounds.size.height, window, cx);
                        entity.update(cx, |field, _| {
                            field.layout = Some((line, origin));
                            field.offset = offset;
                        });
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn utf16_handles_cyrillic_surrogates_and_end_of_text() {
        let text = "ЦП🦀!";
        assert_eq!(super::byte(text, 2), 4);
        assert_eq!(super::byte(text, 3), 4);
        assert_eq!(super::byte(text, 4), 8);
        assert_eq!(super::byte(text, 99), text.len());
    }
}
