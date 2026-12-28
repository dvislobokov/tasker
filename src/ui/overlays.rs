use super::*;
type MenuEntry<'a> = (&'a str, &'static str, Option<bool>, Cmd);
impl Tasker {
    pub(super) fn menu_entries(&self, popup: Popup) -> (&str, Vec<MenuEntry<'_>>) {
        let mut entries: Vec<MenuEntry<'_>> = Vec::new();
        let mut title = "";
        match popup {
            Popup::ProcessView => {
                title = tr::process_display();
                let active = self.prefs.process_view;
                for (text, view) in [
                    (tr::by_application(), ProcessView::Applications),
                    (tr::pid_tree(), ProcessView::Tree),
                    (tr::flat_list(), ProcessView::Flat),
                ] {
                    entries.push((text, "", Some(active == view), Cmd::View(view)));
                }
                if active != ProcessView::Flat {
                    entries.push((
                        tr::expand_all(),
                        "chevron-down",
                        None,
                        Cmd::ExpandBranches(true),
                    ));
                    entries.push((
                        tr::collapse_all(),
                        "chevron-up",
                        None,
                        Cmd::ExpandBranches(false),
                    ));
                }
            }
            Popup::Filters => {
                title = tr::owner_state();
                entries.push((
                    self.owner_filter.as_deref().unwrap_or(tr::all_users()),
                    "chevrons-up-down",
                    None,
                    Cmd::Menu(Popup::Owners),
                ));
                for (text, state) in [
                    (tr::all_states(), None),
                    (tr::running_filter(), Some(false)),
                    (tr::suspended(), Some(true)),
                ] {
                    entries.push((
                        text,
                        "",
                        Some(self.state_filter == state),
                        Cmd::ByState(state),
                    ));
                }
                for (i, name) in [
                    tr::cpu_filter(),
                    tr::memory_filter(),
                    tr::with_connections(),
                ]
                .iter()
                .enumerate()
                {
                    entries.push((name, "", Some(self.filters[i]), Cmd::Filter(i)));
                }
                entries.push((tr::clear_filters(), "rotate-ccw", None, Cmd::ResetFilters));
            }
            Popup::Owners => {
                title = tr::owner();
                entries.push((
                    tr::all_users(),
                    "",
                    Some(self.owner_filter.is_none()),
                    Cmd::ByOwner(None),
                ));
                let owners = self
                    .sample
                    .processes
                    .iter()
                    .map(|p| p.owner.as_str())
                    .collect::<std::collections::BTreeSet<_>>();
                for owner in owners {
                    entries.push((
                        if owner == "—" {
                            tr::unknown_owner()
                        } else {
                            owner
                        },
                        "",
                        Some(self.owner_filter.as_deref() == Some(owner)),
                        Cmd::ByOwner(Some(owner.to_owned())),
                    ));
                }
            }
            Popup::Columns => {
                title = tr::table_view();
                entries.push((
                    tr::flat_list(),
                    "",
                    Some(self.prefs.process_view == ProcessView::Flat),
                    Cmd::View(if self.prefs.process_view == ProcessView::Flat {
                        ProcessView::Applications
                    } else {
                        ProcessView::Flat
                    }),
                ));
                for (i, col) in processes::COLUMNS.iter().enumerate() {
                    if *col == Sort::Gpu && !self.gpu_column() {
                        continue;
                    }
                    entries.push((
                        col.title(),
                        "",
                        Some(self.process_columns()[i]),
                        Cmd::Column(i),
                    ));
                }
                entries.push((tr::show_all(), "columns-3", None, Cmd::ResetColumns));
            }
            Popup::Interval => {
                title = tr::update_interval();
                for (i, text) in [
                    (1, tr::one_second()),
                    (2, tr::two_seconds()),
                    (5, tr::five_seconds()),
                ] {
                    entries.push((text, "", Some(self.prefs.interval == i), Cmd::Interval(i)));
                }
                entries.push((
                    if self.paused {
                        tr::continue_updates()
                    } else {
                        tr::suspend()
                    },
                    if self.paused { "play" } else { "pause" },
                    None,
                    Cmd::Pause,
                ));
            }
            Popup::Level => {
                for (name, level) in [
                    (tr::all_levels(), None),
                    (tr::errors(), Some(Level::Error)),
                    (tr::warnings(), Some(Level::Warn)),
                    (tr::details(), Some(Level::Info)),
                ] {
                    entries.push((name, "", Some(self.log_level == level), Cmd::Level(level)));
                }
            }
            Popup::Row(key) => {
                let Some(p) = self.sample.process(key) else {
                    return ("", entries);
                };
                title = &p.name;
                if self.branch(key).is_some_and(tree::Branch::folded) {
                    entries.push((
                        tr::expand_group(),
                        "chevron-down",
                        None,
                        Cmd::ToggleBranch(key),
                    ));
                    if self.prefs.process_view == ProcessView::Applications {
                        let pinned = self.prefs.pins.contains(&p.pin_id());
                        entries.push((
                            if pinned { tr::unpin() } else { tr::pin() },
                            if pinned { "pin-off" } else { "pin" },
                            None,
                            Cmd::Pin(key),
                        ));
                    }
                    return (title, entries);
                }
                entries.push((tr::details(), "info", None, Cmd::Modal(Modal::Process(key))));
                entries.push((tr::performance(), "activity", None, Cmd::Compare(Some(key))));
                entries.push((tr::connections_title(), "network", None, Cmd::Sockets(key)));
                let pinned = self.prefs.pins.contains(&p.pin_id());
                entries.push((
                    if pinned { tr::unpin() } else { tr::pin() },
                    if pinned { "pin-off" } else { "pin" },
                    None,
                    Cmd::Pin(key),
                ));
                entries.push((tr::copy_pid(), "copy", None, Cmd::Copy(key.pid.to_string())));
                if !p.protected {
                    let action = if p.paused {
                        ProcessAction::Resume
                    } else {
                        ProcessAction::Suspend
                    };
                    entries.push((
                        if p.paused {
                            tr::resume()
                        } else {
                            tr::suspend()
                        },
                        if p.paused { "play" } else { "pause" },
                        None,
                        Cmd::Modal(Modal::Confirm(Confirm::Process(
                            key,
                            p.name.clone(),
                            action,
                        ))),
                    ));
                    entries.push((
                        tr::end_process(),
                        "circle-stop",
                        None,
                        Cmd::Modal(Modal::Confirm(Confirm::Process(
                            key,
                            p.name.clone(),
                            ProcessAction::Terminate,
                        ))),
                    ));
                }
            }
        }
        (title, entries)
    }

    pub(super) fn menu(&self, popup: Popup, at: Point<Pixels>, cx: &mut Context<Self>) -> Div {
        let (title, entries) = self.menu_entries(popup);
        if entries.is_empty() {
            return div();
        }
        let width = 246.;
        let height = 14. + entries.len() as f32 * 34. + if title.is_empty() { 0. } else { 30. };
        let x = f32::from(at.x).clamp(8., self.layout.width - width - 10.);
        let y = (f32::from(at.y) + 6.)
            .min(self.layout.height - height - 8.)
            .max(8.);
        let mut panel = col()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .p(px(6.))
            .bg(PANEL.rgb())
            .rounded(px(10.))
            .border_1()
            .border_color(EDGE.rgb())
            .shadow_lg()
            .occlude();
        if !title.is_empty() {
            panel = panel.child(row().h(px(30.)).px(px(10.)).child(hint(title.to_owned())));
        }
        let mut options = col()
            .max_h(px((self.layout.height - 88.).min(420.)))
            .id("menu-options")
            .track_scroll(&self.menu_scroll)
            .overflow_y_scroll();
        for (i, (text, glyph, on, cmd)) in entries.into_iter().enumerate() {
            let fg = if glyph == "circle-stop" { RED } else { INK };
            let mut item = row()
                .h(px(34.))
                .when(self.menu_selection == Some(i), |d| d.bg(SELECT.rgb()))
                .rounded(px(6.))
                .gap(px(10.))
                .px(px(10.))
                .hover(|d| d.bg(HOVER.rgb()));
            if let Some(on) = on {
                item = item.child(checkbox(on));
            } else {
                item = item.child(icon(glyph, 16., if fg == RED { RED } else { MUTED }));
            }
            options = options.child(self.click(
                ("menu-option", i),
                item.flex_shrink_0().child(label(text.to_string(), 13., fg)),
                cmd,
                cx,
            ));
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .child(
                self.click("close-menu", div().absolute().inset_0(), Cmd::Close, cx)
                    .cursor_default(),
            )
            .child(panel.child(options))
    }
}

fn paragraph(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .text_color(SECOND.rgb())
        .line_height(px(20.))
        .child(text.into())
}

fn confirmation(action: &Confirm) -> (&'static str, String, &'static str, bool) {
    match action {
        Confirm::Process(key, name, ProcessAction::Terminate) => (
            tr::confirm_end(),
            tr::terminate_warning(name, key.pid),
            tr::end_process(),
            true,
        ),
        Confirm::Process(key, name, ProcessAction::Suspend) => (
            tr::suspend_process(),
            tr::suspend_warning(name, key.pid),
            tr::suspend(),
            false,
        ),
        Confirm::Process(key, name, ProcessAction::Resume) => (
            tr::resume_process(),
            format!("{name} · PID {}", key.pid),
            tr::resume(),
            false,
        ),
        Confirm::Service(s, action) => {
            let (title, button, danger) = match action {
                ServiceAction::Start => (tr::start_service(), tr::start(), false),
                ServiceAction::Stop => (tr::stop_service(), tr::stop(), true),
                ServiceAction::Restart => (tr::restart_service(), tr::restart(), true),
                ServiceAction::Automatic(true) => {
                    (tr::enable_service_startup(), tr::enable(), false)
                }
                ServiceAction::Automatic(false) => {
                    (tr::disable_service_startup(), tr::disable(), true)
                }
            };
            let warning = if danger { tr::service_warning() } else { "" };
            (
                title,
                format!(
                    "{} · {}{warning}\n{}",
                    s.title,
                    s.name,
                    tr::service_authorization()
                ),
                button,
                danger,
            )
        }
        Confirm::Startup(item) => {
            let (title, button) = if item.enabled {
                (tr::disable_startup(), tr::disable())
            } else {
                (tr::enable_startup(), tr::enable())
            };
            (title, tr::startup_warning(&item.name), button, item.enabled)
        }
    }
}

// A scaled-down sidebar and process table, using the same colors as the real view.
fn theme_preview(dark: bool) -> Div {
    let stroke = |width: f32, color: Swatch| {
        div()
            .w(px(width))
            .h(px(4.))
            .rounded(px(1.5))
            .bg(color.at(dark))
    };
    let sidebar = col()
        .h_full()
        .w(px(32.))
        .justify_center()
        .items_center()
        .gap(px(7.))
        .bg(RAIL.at(dark))
        .border_r_1()
        .border_color(LINE.at(dark))
        .child(stroke(21., CURVE))
        .child(stroke(21., EDGE))
        .child(stroke(21., EDGE))
        .child(stroke(21., EDGE));
    let mut list = col()
        .flex_1()
        .px(px(8.))
        .gap(px(6.))
        .child(stroke(33., SECOND));
    for (width, usage) in [(42., 26.), (32., 16.), (38., 10.)] {
        list = list.child(
            row()
                .gap(px(5.))
                .child(stroke(4., MUTED))
                .child(stroke(width, EDGE))
                .child(spacer())
                .child(stroke(usage, BAR_FILL)),
        );
    }
    row()
        .w(px(136.))
        .h_full()
        .bg(SURFACE.at(dark))
        .child(sidebar)
        .child(list)
}

fn theme_option(mode: ThemeMode, selected: bool) -> Div {
    let label_text = match mode {
        ThemeMode::System => tr::theme_system(),
        ThemeMode::Light => tr::theme_light(),
        ThemeMode::Dark => tr::theme_dark(),
    };
    let preview = row().size_full().rounded(px(5.)).overflow_hidden();
    let preview = match mode {
        ThemeMode::System => preview
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .overflow_hidden()
                    .child(theme_preview(false).absolute().left_0()),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .overflow_hidden()
                    .child(theme_preview(true).absolute().right_0()),
            ),
        _ => preview.child(theme_preview(mode == ThemeMode::Dark)),
    };
    let border = if selected { CURVE } else { LINE };
    col()
        .flex_1()
        .gap(px(5.))
        .child(
            row()
                .w_full()
                .h(px(66.))
                .p(px(3.))
                .rounded(px(10.))
                .border_2()
                .border_color(border.rgb())
                .when(!selected, |d| d.hover(|d| d.border_color(MUTED.rgb())))
                .child(preview),
        )
        .child(
            row()
                .gap(px(5.))
                .justify_center()
                .when(selected, |d| d.child(icon("check", 14., ACCENT)))
                .child(
                    label(label_text, 13., if selected { ACCENT } else { SECOND })
                        .when(selected, |d| d.font_weight(FontWeight::MEDIUM)),
                ),
        )
}

impl Tasker {
    fn actions(&self, title: &'static str, cmd: Cmd, danger: bool, cx: &mut Context<Self>) -> Div {
        row()
            .justify_end()
            .gap(px(8.))
            .mt(px(18.))
            .child(self.click(
                "cancel",
                button("", tr::cancel(), Tone::Normal),
                Cmd::Close,
                cx,
            ))
            .child(self.click(
                "ok",
                button("", title, if danger { Tone::Delete } else { Tone::Primary }),
                cmd,
                cx,
            ))
    }
    fn settings(&self, cx: &mut Context<Self>) -> Div {
        let mut themes = row().gap(px(10.)).w_full().mt(px(10.)).mb(px(14.));
        for (index, mode) in theme::MODES.into_iter().enumerate() {
            themes = themes.child(self.click(
                ("theme", index),
                theme_option(mode, self.prefs.theme == mode),
                Cmd::Theme(mode),
                cx,
            ));
        }
        let mut interval = row().gap(px(4.));
        for v in [1, 2, 5] {
            let active = v == self.prefs.interval;
            interval = interval.child(
                self.click(
                    ("rate", v as usize),
                    row()
                        .w(px(54.))
                        .h(px(30.))
                        .rounded(px(7.))
                        .justify_center()
                        .bg((if active { SELECT } else { RAIL }).rgb())
                        .hover(|d| d.bg(NAV_SELECTED.rgb()))
                        .child(label(
                            tr::seconds(v),
                            13.,
                            if active { ACCENT } else { SECOND },
                        )),
                    Cmd::Interval(v),
                    cx,
                ),
            );
        }
        let mut panel = col()
            .child(
                row()
                    .gap(px(4.))
                    .child(label(tr::theme(), 14., INK))
                    .child(spacer())
                    .child(keys("←"))
                    .child(keys("→")),
            )
            .child(themes)
            .child(line())
            .child(
                row()
                    .justify_between()
                    .h(px(52.))
                    .child(label(tr::update_interval(), 14., INK))
                    .child(interval),
            );
        for (i, (text, on, cmd)) in [
            (tr::compact_rows(), self.prefs.compact, Cmd::Compact),
            (tr::cpu_bars(), self.prefs.bars, Cmd::Bars),
            (tr::compact_sidebar(), self.prefs.collapsed, Cmd::Collapse),
        ]
        .into_iter()
        .enumerate()
        {
            panel = panel.child(
                self.click(
                    ("pref", i),
                    row()
                        .justify_between()
                        .h(px(48.))
                        .border_t_1()
                        .border_color(LINE.rgb())
                        .child(label(text, 14., INK))
                        .child(toggle(on)),
                    cmd,
                    cx,
                ),
            );
        }
        panel.child(line()).child(
            row()
                .mt(px(18.))
                .gap(px(10.))
                .child(icon("tasker", 20., ACCENT))
                .child(hint(concat!("Tasker  ", env!("CARGO_PKG_VERSION"))))
                .child(spacer())
                .child(self.click(
                    "done",
                    button("", tr::done(), Tone::Primary),
                    Cmd::Close,
                    cx,
                )),
        )
    }
    fn picker_search(&self) -> Div {
        row()
            .h(px(36.))
            .gap(px(8.))
            .px(px(10.))
            .border_1()
            .border_color(EDGE.rgb())
            .rounded(px(7.))
            .flex_shrink_0()
            .child(icon("search", 16., MUTED))
            .child(div().h(px(20.)).flex_1().child(self.program.clone()))
    }

    fn sources(&self, cx: &mut Context<Self>) -> Div {
        let query = self.program.read(cx).text.trim().to_lowercase();
        let rows = self
            .services
            .iter()
            .enumerate()
            .filter(|(_, s)| s.matches(&query))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        let mut body = col().gap(px(10.)).child(self.picker_search()).child(
            self.click(
                "all-sources",
                row()
                    .h(px(36.))
                    .px(px(6.))
                    .gap(px(12.))
                    .rounded(px(6.))
                    .hover(|d| d.bg(RAIL.rgb()))
                    .child(icon("scroll-text", 18., ACCENT))
                    .child(label(tr::all_services(), 14., ACCENT)),
                Cmd::Journal(None),
                cx,
            ),
        );
        if self.services_busy && self.services.is_empty() {
            return body.child(hint(tr::loading_services()));
        }
        if let Some(err) = &self.services_error {
            return body.child(paragraph(err.clone()));
        }
        if rows.is_empty() {
            return body.child(hint(tr::no_services()));
        }
        let list = uniform_list(
            "source-picker",
            rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        this.services.get(*rows.get(index)?).map(|service| {
                            let active = this
                                .log_filter
                                .as_ref()
                                .is_some_and(|s| s.name == service.name);
                            let choice = table_row(46., active)
                                .px(px(6.))
                                .gap(px(12.))
                                .child(icon("cog", 18., MUTED))
                                .child(
                                    col()
                                        .flex_1()
                                        .child(label(service.title.clone(), 13., INK).w_full())
                                        .child(hint(service.name.clone()).w_full()),
                                );
                            this.click(
                                ("source", index),
                                choice,
                                Cmd::Journal(Some(service.clone())),
                                cx,
                            )
                        })
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .size_full();
        body = body.child(
            div()
                .h(px((self.layout.height - 250.).clamp(170., 380.)))
                .child(list),
        );
        body
    }

    fn pin_chooser(&self, cx: &mut Context<Self>) -> Div {
        let mut seen = std::collections::HashSet::new();
        let mut rows = Vec::new();
        for path in &self.prefs.pins {
            if !seen.insert(path.clone()) {
                continue;
            }
            let bin = std::path::Path::new(path)
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or(path)
                .to_owned();
            rows.push((bin, Cmd::Unpin(path.clone()), true));
        }
        let mut candidates = self
            .sample
            .processes
            .iter()
            .filter(|p| p.kind != Kind::System)
            .collect::<Vec<_>>();
        candidates.sort_by_cached_key(|p| (p.kind != Kind::App, p.name.to_lowercase()));
        for p in candidates {
            if seen.insert(p.pin_id()) {
                rows.push((p.binary.clone(), Cmd::Pin(p.key), false));
            }
        }
        let query = self.program.read(cx).text.trim().to_lowercase();
        rows.retain(|(bin, _, _)| {
            query.is_empty()
                || bin.to_lowercase().contains(&query)
                || tasker::monitor::display_name(bin)
                    .to_lowercase()
                    .contains(&query)
        });
        if rows.is_empty() {
            return col()
                .gap(px(12.))
                .child(self.picker_search())
                .child(hint(tr::no_apps()));
        }
        let list = uniform_list(
            "pin-picker",
            rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|i| {
                        let (bin, cmd, pinned) = &rows[i];
                        let item = table_row(42., false)
                            .px(px(6.))
                            .gap(px(12.))
                            .child(app_icon(bin, 20.))
                            .child(label(tasker::monitor::display_name(bin), 14., INK).flex_1())
                            .child(icon(
                                if *pinned { "pin-off" } else { "pin" },
                                16.,
                                if *pinned { ACCENT } else { MUTED },
                            ));
                        this.click(("pin-choice", i), item, cmd.clone(), cx)
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .size_full();
        col().gap(px(12.)).child(self.picker_search()).child(
            div()
                .h(px((self.layout.height - 230.).clamp(170., 380.)))
                .child(list),
        )
    }
    fn process_detail(&self, key: ProcessKey, cx: &mut Context<Self>) -> Div {
        let Some(p) = self.sample.process(key) else {
            return empty("info", tr::process_exited(), format!("PID {}", key.pid));
        };
        let path = p.exe.as_ref().map(|v| v.to_string_lossy().to_string());
        let pinned = self.prefs.pins.contains(&p.pin_id());
        let mut body = col()
            .child(
                row()
                    .gap(px(12.))
                    .mb(px(8.))
                    .child(self.process_icon(p, 28.))
                    .child(heading(p.name.clone()))
                    .child(spacer())
                    .child(self.click(
                        "toggle-pin",
                        button(
                            if pinned { "pin-off" } else { "pin" },
                            if pinned { tr::unpin() } else { tr::pin() },
                            Tone::Normal,
                        ),
                        Cmd::Pin(key),
                        cx,
                    )),
            )
            .child(info_row("PID", format!("{}", key.pid)))
            .child(info_row(tr::user(), p.owner.clone()))
            .child(info_row(tr::uptime(), duration(p.runtime)))
            .child(info_row(
                tr::cpu_memory(),
                format!(
                    "{} %  ·  {}",
                    decimal(p.usage.cpu as f64, 1),
                    memory(p.usage.memory)
                ),
            ));
        if self.sample.measured {
            body = body
                .child(info_row(tr::read(), io_speed(p.usage.disk.read)))
                .child(info_row(tr::write(), io_speed(p.usage.disk.write)));
        }
        for gpu in &self.sample.gpus {
            if let Some(busy) = gpu.process_busy(p.key.pid) {
                body = body.child(info_row(gpu.name.clone(), speed(busy as f64, "%")));
            }
        }
        if let Some(threads) = p.threads {
            body = body.child(info_row(tr::threads(), threads.to_string()));
        }
        if let Some(parent) = p.parent {
            let name = self
                .sample
                .by_pid(parent)
                .map(|p| format!("{} · PID {parent}", p.name))
                .unwrap_or_else(|| format!("PID {parent}"));
            body = body.child(info_row(tr::parent_process(), name));
        }
        if let Some(path) = path {
            body = body.child(
                self.click(
                    "copy-path",
                    row()
                        .mt(px(12.))
                        .gap(px(10.))
                        .child(hint(path.clone()).flex_1())
                        .child(icon("copy", 16., MUTED)),
                    Cmd::Copy(path),
                    cx,
                ),
            );
        }
        body.child(
            row()
                .gap(px(8.))
                .mt(px(18.))
                .child(self.click(
                    "to-chart",
                    button("activity", tr::performance(), Tone::Normal),
                    Cmd::Compare(Some(key)),
                    cx,
                ))
                .child(self.click(
                    "to-sockets",
                    button("network", tr::connections(), Tone::Normal),
                    Cmd::Sockets(key),
                    cx,
                )),
        )
    }
    pub(super) fn dialog(&self, modal: Modal, window: &Window, cx: &mut Context<Self>) -> Div {
        let (title, body) = match modal {
            Modal::Confirm(action) => {
                let (title, description, ok, danger) = confirmation(&action);
                (
                    title,
                    col().child(paragraph(description)).child(self.actions(
                        ok,
                        Cmd::Accept,
                        danger,
                        cx,
                    )),
                )
            }
            Modal::Settings => (tr::settings(), self.settings(cx)),
            Modal::Sources => (tr::event_source(), self.sources(cx)),
            Modal::Pins => (tr::pin_process(), self.pin_chooser(cx)),
            Modal::Process(key) => (tr::process_details(), self.process_detail(key, cx)),
            Modal::Service(service) => (
                tr::service_details(),
                col()
                    .gap(px(12.))
                    .child(heading(service.title.clone()))
                    .child(hint(service.name.clone()))
                    .child(status(service.state))
                    .child(paragraph(service.description.clone())),
            ),
            Modal::Launch => {
                let focused = self.program.read(cx).focus.is_focused(window);
                let field = row()
                    .flex_1()
                    .h(px(38.))
                    .px(px(10.))
                    .border_1()
                    .border_color((if focused { CURVE } else { EDGE }).rgb())
                    .rounded(px(8.))
                    .child(div().flex_1().h(px(20.)).child(self.program.clone()));
                (
                    tr::run_program(),
                    col()
                        .gap(px(10.))
                        .child(row().gap(px(8.)).child(field).child(self.click(
                            "browse",
                            button("folder-open", tr::overview(), Tone::Normal),
                            Cmd::Choose,
                            cx,
                        )))
                        .child(hint(tr::executable_hint()))
                        .child(self.actions(tr::start(), Cmd::Launch, false, cx)),
                )
            }
            Modal::Shortcuts => {
                let mut body = col();
                let mac = cfg!(target_os = "macos");
                for (title, binding) in [
                    (tr::switch_view(), if mac { "⌥ 1 – 6" } else { "Alt 1 – 6" }),
                    (tr::search(), if mac { "⌘ K" } else { "Ctrl K" }),
                    (tr::pause_refresh(), tr::space()),
                    (tr::refresh(), "F5"),
                    (tr::select_row(), "↑   ↓"),
                    (tr::collapse_branch(), "←   →"),
                    (tr::process_details(), "Enter"),
                    (tr::process_menu(), "Shift F10"),
                    (tr::end_with_confirmation(), "Delete"),
                    (
                        tr::run_program(),
                        if mac { "⌘ Enter" } else { "Ctrl Enter" },
                    ),
                    (tr::settings(), if mac { "⌘ ," } else { "Ctrl ," }),
                    (tr::close_or_deselect(), "Esc"),
                ] {
                    body = body.child(
                        row()
                            .justify_between()
                            .h(px(36.))
                            .child(label(title, 13., INK))
                            .child(keys(binding)),
                    );
                }
                (tr::shortcuts(), body)
            }
            Modal::Device => {
                let h = &self.sample.host;
                let mut body = col()
                    .child(info_row(tr::computer_name(), h.name.clone()))
                    .child(info_row(tr::system(), h.os.clone()))
                    .child(info_row(tr::processor(), h.cpu_name.clone()))
                    .child(info_row(tr::logical_cores(), h.cores.to_string()))
                    .child(info_row(tr::memory(), memory(h.total_memory)))
                    .child(info_row(tr::uptime(), duration(h.uptime)));
                for (i, gpu) in self.sample.gpus.iter().enumerate() {
                    body = body.child(info_row(format!("GPU {i}"), gpu.name.clone()));
                }
                if let Some((mount, total, available)) = &h.storage {
                    body = body.child(info_row(
                        tr::free_mount(mount),
                        tr::capacity(memory(*available), memory(*total)),
                    ));
                }
                (tr::this_computer(), body)
            }
            Modal::Log(event) => {
                let full = format!(
                    "{} · {} · {}\n{}",
                    event.time(true),
                    event.level.label(),
                    event.source,
                    event.message
                );
                (
                    tr::event(),
                    col()
                        .gap(px(10.))
                        .child(
                            label(event.source.clone(), 14., INK).font_weight(FontWeight::MEDIUM),
                        )
                        .child(
                            row()
                                .gap(px(8.))
                                .child(dot(level_color(event.level)))
                                .child(hint(event.level.label()))
                                .child(hint(event.time(true))),
                        )
                        .child(line())
                        .child(
                            div()
                                .max_h(px(240.))
                                .id("message-body")
                                .overflow_y_scroll()
                                .child(paragraph(event.message)),
                        )
                        .child(row().justify_end().child(self.click(
                            "copy-log",
                            button("copy", tr::copy(), Tone::Normal),
                            Cmd::Copy(full),
                            cx,
                        ))),
                )
            }
            Modal::Connection(socket) => {
                let mut body = col()
                    .child(info_row(tr::protocol(), socket.protocol))
                    .child(info_row(tr::status(), socket.state))
                    .child(info_row(tr::local_address(), socket.local.clone()))
                    .child(info_row(
                        tr::remote_address(),
                        socket.remote.clone().unwrap_or_else(|| "—".into()),
                    ));
                let mut actions = row().mt(px(16.)).gap(px(8.)).child(self.click(
                    "copy-ip",
                    button("copy", tr::copy_address(), Tone::Normal),
                    Cmd::Copy(socket.remote.unwrap_or(socket.local)),
                    cx,
                ));
                if let Some(pid) = socket.pid
                    && let Some(p) = self.sample.by_pid(pid)
                {
                    body = body.child(info_row(tr::process(), format!("{} · PID {pid}", p.name)));
                    actions = actions.child(self.click(
                        "to-owner",
                        button("arrow-up-right", tr::go_to_process(), Tone::Link),
                        Cmd::ToPid(pid),
                        cx,
                    ));
                }
                (tr::connection_details(), body.child(actions))
            }
            Modal::Startup(item) => {
                let mut body = col()
                    .gap(px(10.))
                    .child(heading(item.name.clone()))
                    .child(hint(item.source.clone()))
                    .child(
                        div()
                            .id("command-line")
                            .max_h(px(160.))
                            .overflow_y_scroll()
                            .child(paragraph(item.command.clone())),
                    );
                if item.editable {
                    body = body.child(row().justify_end().child(self.click(
                        "toggle-start",
                        button(
                            "",
                            if item.enabled {
                                tr::disable()
                            } else {
                                tr::enable()
                            },
                            Tone::Normal,
                        ),
                        Cmd::Modal(Modal::Confirm(Confirm::Startup(item))),
                        cx,
                    )));
                } else {
                    body = body.child(hint(tr::read_only()));
                }
                (tr::startup(), body)
            }
        };
        let panel = col()
            .w(px(504.))
            .max_h(px(self.layout.height - 44.))
            .p(px(22.))
            .gap(px(14.))
            .rounded(px(14.))
            .bg(PANEL.rgb())
            .border_1()
            .border_color(LINE.rgb())
            .shadow_xl()
            .occlude()
            .child(
                row()
                    .flex_shrink_0()
                    .justify_between()
                    .child(
                        label(title, 19., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(px(26.)),
                    )
                    .child(self.click(
                        "close-dialog",
                        button("x", "", Tone::Plain).size(px(28.)),
                        Cmd::Close,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("dialog-scroll")
                    .overflow_y_scroll()
                    .min_h_0()
                    .child(body),
            );
        row()
            .absolute()
            .inset_0()
            .justify_center()
            .occlude()
            .bg(scrim())
            .child(
                self.click(
                    "dialog-backdrop",
                    div().absolute().inset_0(),
                    Cmd::Close,
                    cx,
                )
                .cursor_default(),
            )
            .child(panel)
    }
}
