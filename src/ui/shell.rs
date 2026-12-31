use super::*;

impl Tasker {
    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let mini = self.layout.collapsed;
        let mut rail = col()
            .w(px(self.layout.rail))
            .flex_shrink_0()
            .h_full()
            .bg(RAIL.rgb())
            .border_r_1()
            .border_color(LINE.rgb())
            .px(px(if mini { 8. } else { 16. }));
        let mark = self
            .layout
            .heading_row()
            .px(px(if mini { 0. } else { 8. }))
            .gap(px(9.))
            .when(mini, |d| d.justify_center())
            .child(self.click(
                "brand",
                row().child(icon("tasker", 28., ACCENT)),
                if mini {
                    Cmd::Collapse
                } else {
                    Cmd::Go(Page::Processes)
                },
                cx,
            ))
            .when(!mini, |d| {
                d.child(label("Tasker", 20., INK).font_weight(FontWeight::SEMIBOLD))
                    .child(spacer())
                    .child(self.click(
                        "rail-toggle",
                        button("panel-left", "", Tone::Plain).size(px(26.)),
                        Cmd::Collapse,
                        cx,
                    ))
            });
        let palette = row()
            .h(px(34.))
            .flex_shrink_0()
            .mb(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(LINE.rgb())
            .bg(SURFACE.rgb())
            .hover(|d| d.bg(HOVER.rgb()))
            .gap(px(8.))
            .when(mini, |d| d.justify_center())
            .when(!mini, |d| d.px(px(10.)))
            .child(icon("search", 16., MUTED))
            .when(!mini, |d| {
                d.child(label(tr::search(), 13., SECOND))
                    .child(spacer())
                    .child(keys(if cfg!(target_os = "macos") {
                        "⌘ K"
                    } else {
                        "Ctrl K"
                    }))
            });
        rail =
            rail.child(mark)
                .child(self.click("palette", palette, Cmd::Modal(Modal::Palette), cx));
        let mut nav = col()
            .gap(px(if self.layout.height < 580. { 1. } else { 4. }))
            .flex_shrink_0();
        for (i, page) in Page::ALL.iter().copied().enumerate() {
            let active = page == self.page;
            let color = if active { NAV_INK } else { SECOND };
            let el = row()
                .h(px(36.))
                .gap(px(if self.layout.rail < 240. { 8. } else { 12. }))
                .rounded(px(8.))
                .when(mini, |d| d.justify_center())
                .when(!mini, |d| {
                    d.px(px(if self.layout.rail < 240. { 7. } else { 12. }))
                })
                .when(active, |d| {
                    d.bg(NAV_SELECTED.rgb()).font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |d| d.hover(|h| h.bg(NAV_HOVER.rgb())))
                .child(icon(page.icon(), 18., color))
                .when(!mini, |d| {
                    d.child(label(
                        page.title(),
                        if self.layout.rail < 224. { 13. } else { 14. },
                        color,
                    ))
                });
            nav = nav.child(self.click(("page", i), el, Cmd::Go(page), cx));
        }
        rail = rail.child(nav);
        let short = self.layout.height < 740.;
        if !mini && !short {
            let mut pins = col()
                .flex_1()
                .mt(px(20.))
                .pt(px(14.))
                .border_t_1()
                .border_color(LINE.rgb())
                .child(
                    row()
                        .h(px(28.))
                        .flex_shrink_0()
                        .pl(px(12.))
                        .pr(px(2.))
                        .justify_between()
                        .child(hint(tr::pinned()))
                        .child(self.click(
                            "add-pin",
                            button("plus", "", Tone::Plain).size(px(28.)),
                            Cmd::Modal(Modal::Pins),
                            cx,
                        )),
                );
            let mut list = col()
                .id("pin-list")
                .overflow_y_scroll()
                .min_h_0()
                .gap(px(4.));
            if self.prefs.pins.is_empty() {
                list = list.child(
                    self.click(
                        "choose-pin",
                        row()
                            .h(px(36.))
                            .rounded(px(7.))
                            .px(px(12.))
                            .gap(px(10.))
                            .hover(|d| d.bg(HOVER.rgb()))
                            .child(icon("pin", 16., MUTED))
                            .child(label(tr::pin_process(), 13., MUTED)),
                        Cmd::Modal(Modal::Pins),
                        cx,
                    ),
                );
            }
            for (i, id) in self.prefs.pins.iter().enumerate() {
                let found = self
                    .sample
                    .processes
                    .iter()
                    .filter(|p| p.exe.as_ref().and_then(|v| v.to_str()).unwrap_or(&p.binary) == id)
                    .max_by(|a, b| a.usage.cpu.total_cmp(&b.usage.cpu));
                let binary = std::path::Path::new(id)
                    .file_name()
                    .and_then(|v| v.to_str())
                    .unwrap_or(id);
                let name = found.map_or_else(
                    || {
                        tasker::monitor::app_identity(id).map_or_else(
                            || tasker::monitor::display_name(binary),
                            |(name, _)| name.to_owned(),
                        )
                    },
                    |p| p.name.clone(),
                );
                let el = row()
                    .h(px(36.))
                    .flex_shrink_0()
                    .gap(px(10.))
                    .rounded(px(7.))
                    .px(px(10.))
                    .hover(|d| d.bg(HOVER.rgb()))
                    .child(found.map_or_else(|| app_icon(id, 18.), |p| self.process_icon(p, 18.)))
                    .child(label(name, 13., if found.is_some() { INK } else { MUTED }).flex_1())
                    .child(
                        hint(found.map_or_else(
                            || "—".into(),
                            |p| format!("{} %", decimal(p.usage.cpu as f64, 1)),
                        ))
                        .flex_shrink_0(),
                    );
                list = list.child(self.click(
                    ("pin", i),
                    el,
                    found.map_or(Cmd::Modal(Modal::Pins), |p| Cmd::ToPid(p.key.pid)),
                    cx,
                ));
            }
            pins = pins.child(list);
            rail = rail.child(pins);
        } else {
            rail = rail.child(spacer());
        }
        for (id, glyph, title, modal) in [
            ("keys", "keyboard", tr::shortcuts(), Modal::Shortcuts),
            ("config", "settings", tr::settings(), Modal::Settings),
        ] {
            let el = row()
                .h(px(36.))
                .flex_shrink_0()
                .mb(px(4.))
                .gap(px(12.))
                .rounded(px(8.))
                .hover(|d| d.bg(HOVER.rgb()))
                .when(mini, |d| d.justify_center())
                .when(!mini, |d| d.px(px(12.)))
                .child(icon(glyph, 18., SECOND))
                .when(!mini, |d| {
                    d.child(label(
                        title,
                        if self.layout.rail < 224. { 13. } else { 14. },
                        SECOND,
                    ))
                });
            rail = rail.child(self.click(id, el, Cmd::Modal(modal), cx));
        }
        let host = &self.sample.host;
        let device = row()
            .h(px(if short { 52. } else { 80. }))
            .flex_shrink_0()
            .mt(px(if short { 4. } else { 12. }))
            .px(px(7.))
            .gap(px(10.))
            .border_t_1()
            .border_color(LINE.rgb())
            .hover(|d| d.bg(HOVER.rgb()))
            .child(
                row()
                    .relative()
                    .size(px(34.))
                    .flex_shrink_0()
                    .bg(SURFACE.rgb())
                    .border_1()
                    .border_color(LINE.rgb())
                    .rounded(px(9.))
                    .justify_center()
                    .child(icon("monitor", 18., SECOND))
                    .child(
                        dot(if self.ready { OK } else { WARN })
                            .absolute()
                            .size(px(11.))
                            .bottom(px(-2.))
                            .right(px(-2.))
                            .border_2()
                            .border_color(SURFACE.rgb()),
                    ),
            )
            .when(!mini, |d| {
                d.child(
                    col()
                        .w(px(self.layout.rail - 120.))
                        .line_height(px(17.))
                        .child(
                            label(host.name.clone(), 13., INK)
                                .w_full()
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(hint(host.os.clone()).w_full()),
                )
                .child(icon("chevrons-up-down", 16., MUTED))
            });
        rail.child(self.click("host", device, Cmd::Modal(Modal::Device), cx))
    }

    pub(super) fn header(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let width = self.layout.content;
        let compact = width < 870.;
        let mut header = self.layout.heading_row().gap(px(8.)).child(
            label(self.page.title(), if compact { 24. } else { 28. }, INK)
                .line_height(px(36.))
                .font_weight(FontWeight::MEDIUM)
                .flex_shrink_0(),
        );
        if self.page != Page::Performance {
            let active = self.search.read(cx).focus.is_focused(window);
            let field = row()
                .h(px(36.))
                .w(px(
                    (self.layout.width * 0.23).clamp(if compact { 192. } else { 240. }, 352.)
                ))
                .gap(px(8.))
                .pl(px(12.))
                .pr(px(8.))
                .mr(px(4.))
                .rounded(px(8.))
                .border_1()
                .border_color((if active { CURVE } else { EDGE }).rgb())
                .child(self.click(
                    "focus-search",
                    row().child(icon("search", 16., MUTED)),
                    Cmd::Search,
                    cx,
                ))
                .child(
                    div()
                        .min_w_0()
                        .h(px(20.))
                        .flex_1()
                        .child(self.search.clone()),
                )
                .when(!self.query.is_empty(), |d| {
                    d.child(self.click(
                        "clear-search",
                        row().child(icon("x", 14., MUTED)),
                        Cmd::Clear,
                        cx,
                    ))
                })
                .when(self.query.is_empty() && !active && !compact, |d| {
                    d.child(self.click(
                        "ctrl-f",
                        keys(if cfg!(target_os = "macos") {
                            "⌘ F"
                        } else {
                            "Ctrl F"
                        }),
                        Cmd::Search,
                        cx,
                    ))
                });
            header = header
                .child(
                    label(
                        if self.page == Page::Processes {
                            self.counts[self.tab]
                        } else {
                            self.rows.len()
                        }
                        .to_string(),
                        18.,
                        MUTED,
                    )
                    .ml(px(4.))
                    .mt(px(3.))
                    .flex_shrink_0(),
                )
                .child(spacer())
                .child(field);
        } else {
            header = header.child(spacer()).child(self.click(
                "temperatures",
                button("thermometer", tr::temperatures(), Tone::Normal),
                Cmd::Modal(Modal::Temperatures),
                cx,
            ));
        }
        header = header.child(self.click(
            "pause",
            button(if self.paused { "play" } else { "pause" }, "", Tone::Normal),
            Cmd::Pause,
            cx,
        ));
        let (button, action) = match self.page {
            Page::Processes => (
                button(
                    "plus",
                    if width < 730. { "" } else { tr::start() },
                    Tone::Primary,
                ),
                Cmd::Modal(Modal::Launch),
            ),
            Page::Journal => (
                button(
                    "download",
                    if compact { "" } else { tr::export() },
                    Tone::Normal,
                ),
                Cmd::Export,
            ),
            Page::Performance => (
                button("sliders-horizontal", "", Tone::Normal),
                Cmd::Modal(Modal::Settings),
            ),
            _ => (button("refresh-cw", "", Tone::Normal), Cmd::Refresh),
        };
        header.child(self.click("main-action", button, action, cx))
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> Div {
        if self.page == Page::Processes
            && let Some(process) = self.selected.and_then(|id| self.sample.process(id))
        {
            return self.selection_bar(process, cx);
        }
        let text = if self.paused {
            tr::updates_paused().into()
        } else if self.prefs.interval == 1 {
            tr::every_second().into()
        } else {
            tr::every_seconds(self.prefs.interval)
        };
        row()
            .h(px(40.))
            .flex_shrink_0()
            .border_t_1()
            .border_color(LINE.rgb())
            .gap(px(16.))
            .px(px(self.layout.pad))
            .child(
                self.click(
                    "interval",
                    row()
                        .gap(px(8.))
                        .rounded(px(6.))
                        .h(px(28.))
                        .hover(|d| d.bg(HOVER.rgb()))
                        .child(dot(if self.paused { WARN } else { OK }))
                        .child(label(text, 12., SECOND))
                        .child(icon("chevron-down", 13., SECOND)),
                    Cmd::Menu(Popup::Interval),
                    cx,
                ),
            )
            .child(vline(13.))
            .child(hint(tr::uptime_value(duration(self.sample.host.uptime))))
            .child(spacer())
            .child(hint(if self.busy {
                tr::working()
            } else if self.ready {
                tr::local_system()
            } else {
                tr::connecting()
            }))
    }

    pub(super) fn tabs(&self, names: &[&'static str], cx: &mut Context<Self>) -> Div {
        let mut group = row().gap(px(if self.layout.content < 850. { 1. } else { 4. }));
        for (i, name) in names.iter().enumerate() {
            let active = self.tab == i;
            let tab = row()
                .h(px(32.))
                .gap(px(8.))
                .px(px(if self.layout.content < 850. { 8. } else { 12. }))
                .rounded(px(8.))
                .when(active, |d| d.bg(TAB_ACTIVE.rgb()))
                .when(!active, |d| d.hover(|d| d.bg(RAIL.rgb())))
                .child(
                    label(*name, 13., if active { INK } else { SECOND })
                        .when(active, |d| d.font_weight(FontWeight::MEDIUM)),
                )
                .when(
                    self.layout.content > 790. || active || self.page == Page::Startup,
                    |d| d.child(hint(self.counts[i].to_string())),
                );
            group = group.child(self.click(("tab", i), tab, Cmd::Tab(i), cx));
        }
        group
    }
}
