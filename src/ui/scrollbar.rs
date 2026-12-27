use super::*;
use std::cell::Cell;
use std::rc::Rc;

/// All list coordinates are logical pixels, including on high-DPI displays.
#[derive(Clone, Copy, Default)]
struct Track {
    origin: f32,
    travel: f32,
    thumb: f32,
    offset: f32,
    maximum: f32,
}
impl Track {
    fn new(top: f32, height: f32, offset: f32, maximum: f32) -> Self {
        if maximum <= 0. || height <= 0. {
            return Self::default();
        }
        let thumb = (height * height / (height + maximum)).max(28.).min(height);
        let travel = height - thumb;
        let offset = (-offset / maximum).clamp(0., 1.) * travel;
        Self {
            origin: top,
            travel,
            thumb,
            offset,
            maximum,
        }
    }
    fn scroll_y(self, y: f32, grab: f32) -> f32 {
        if self.travel <= 0. {
            return 0.;
        }
        -((y - self.origin - grab) / self.travel).clamp(0., 1.) * self.maximum
    }
}
pub(super) struct Drag {
    handle: ScrollHandle,
    track: Track,
    grab: f32,
}
impl Drag {
    fn update(&self, y: Pixels) {
        self.handle
            .set_offset(point(px(0.), px(self.track.scroll_y(y.into(), self.grab))));
    }
}

impl Tasker {
    pub(super) fn move_thumb(
        &mut self,
        ev: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(drag) = &self.drag {
            if ev.pressed_button != Some(MouseButton::Left) {
                self.drag = None;
                return;
            }
            drag.update(ev.position.y);
            cx.notify();
        }
    }

    pub(super) fn list_frame(
        &self,
        list: UniformList,
        scroll: &UniformListScrollHandle,
        cx: &mut Context<Self>,
    ) -> Div {
        let handle = scroll.0.borrow().base_handle.clone();
        let geometry = Rc::new(Cell::new(Track::default()));
        let painted = geometry.clone();
        let target = handle.clone();
        let rail = div()
            .absolute()
            .right_0()
            .top_0()
            .bottom_0()
            .w(px(9.))
            .id(if std::ptr::eq(scroll, &self.log_scroll) {
                "log-scroll-track"
            } else {
                "scroll-track"
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    let track = geometry.get();
                    if track.travel <= 0. {
                        return;
                    }
                    let at = f32::from(ev.position.y) - track.origin - track.offset;
                    let grab = if (0.0..=track.thumb).contains(&at) {
                        at
                    } else {
                        track.thumb / 2.
                    };
                    let drag = Drag {
                        handle: target.clone(),
                        track,
                        grab,
                    };
                    drag.update(ev.position.y);
                    this.drag = Some(drag);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let track = Track::new(
                            bounds.top().into(),
                            bounds.size.height.into(),
                            handle.offset().y.into(),
                            handle.max_offset().height.into(),
                        );
                        painted.set(track);
                        if track.travel > 0. {
                            let hover = bounds.contains(&window.mouse_position());
                            let thumb = Bounds::new(
                                point(bounds.left() + px(2.), bounds.top() + px(track.offset)),
                                size(px(if hover { 6. } else { 4. }), px(track.thumb)),
                            );
                            window.paint_quad(quad(
                                thumb,
                                px(3.),
                                (if hover { SCROLL_HOVER } else { SCROLL }).rgb(),
                                px(0.),
                                rgba(0),
                                BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .size_full(),
            );
        div().flex_1().min_h_0().relative().child(list).child(rail)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn drag_preserves_grab_offset_and_clamps_to_both_ends() {
        let track = super::Track::new(100., 300., -300., 600.);
        assert_eq!(track.thumb, 100.);
        assert_eq!(track.scroll_y(214., 14.), -300.);
        assert_eq!(track.scroll_y(0., 14.), 0.);
        assert_eq!(track.scroll_y(500., 14.), -600.);
    }
}
