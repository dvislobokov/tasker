use super::*;

pub(super) const COLUMNS: [Sort; 9] = [
    Sort::Pid,
    Sort::Owner,
    Sort::Cpu,
    Sort::Memory,
    Sort::Disk,
    Sort::Network,
    Sort::Gpu,
    Sort::Read,
    Sort::Write,
];
impl Tasker {
    pub(super) fn gpu_column(&self) -> bool {
        self.sample.gpus.iter().any(|gpu| !gpu.processes.is_empty())
    }
    pub(super) fn process_columns(&self) -> [bool; 9] {
        let mut columns = self.prefs.columns;
        if self.io_columns {
            columns[4] = self.io_sort == Sort::Disk;
            columns[7..].fill(true);
        }
        columns
    }
    fn widths(&self) -> [f32; 9] {
        let w = self.layout.content;
        let columns = self.process_columns();
        let gpu = columns[6] && self.gpu_column();
        let ratio = if gpu { 0.111 } else { 0.13 };
        let mut widths = [
            (w * 0.08).clamp(72., 105.),
            (w * 0.13).max(120.),
            (w * ratio).max(96.),
            (w * ratio).max(100.),
            (w * ratio).max(104.),
            (w * ratio).max(90.),
            if gpu { (w * 0.08).clamp(80., 118.) } else { 0. },
            (w * 0.094).clamp(98., 128.),
            (w * 0.094).clamp(98., 128.),
        ];
        for (i, col) in widths.iter_mut().enumerate() {
            if !columns[i] {
                *col = 0.;
            }
        }
        for i in [4, 1, 5, 6, 0, 3] {
            if w - widths.iter().sum::<f32>() < 240.
                && self.sort != COLUMNS[i]
                && (i != 4 || columns[7] || columns[8] || widths[1] == 0.)
            {
                widths[i] = 0.;
            }
        }
        widths
    }

    pub(super) fn processes(&self, cx: &mut Context<Self>) -> Div {
        let tight = self.layout.content < 885.;
        let view = match self.prefs.process_view {
            ProcessView::Applications => tr::groups(),
            ProcessView::Tree => tr::pid_tree_compact(),
            ProcessView::Flat => tr::list(),
        };
        let tools = toolbar()
            .child(self.tabs(
                &[
                    tr::all(),
                    tr::applications(),
                    tr::background(),
                    tr::system_processes(),
                ],
                cx,
            ))
            .child(spacer())
            .child(self.click(
                "file-users",
                button("file-search", "", Tone::Plain),
                Cmd::Modal(Modal::FileUsers),
                cx,
            ))
            .child(
                self.click(
                    "process-view",
                    button("list-tree", if tight { "" } else { view }, Tone::Plain)
                        .when(!tight, |d| d.child(icon("chevron-down", 13., SECOND))),
                    Cmd::Menu(Popup::ProcessView),
                    cx,
                ),
            )
            .child(self.click(
                "filters",
                button(
                    "list-filter",
                    if tight { "" } else { tr::filters() },
                    if self.filters.iter().any(|v| *v)
                        || self.owner_filter.is_some()
                        || self.state_filter.is_some()
                    {
                        Tone::Link
                    } else {
                        Tone::Plain
                    },
                ),
                Cmd::Menu(Popup::Filters),
                cx,
            ))
            .child(self.click(
                "columns",
                button(
                    "columns-3",
                    if tight { "" } else { tr::columns() },
                    Tone::Plain,
                ),
                Cmd::Menu(Popup::Columns),
                cx,
            ));
        let widths = self.widths();
        let mut header = table_header();
        for (i, sort) in std::iter::once(Sort::Name).chain(COLUMNS).enumerate() {
            if i > 0 && widths[i - 1] == 0. {
                continue;
            }
            let active = self.sort == sort;
            let col = if i == 0 {
                grow_cell()
            } else {
                cell(widths[i - 1], i != 2)
            };
            let col = col
                .gap(px(4.))
                .hover(|d| d.bg(HOVER.rgb()))
                .child(label(
                    sort.title(),
                    12.,
                    if active { ACCENT } else { SECOND },
                ))
                .when(active, |d| {
                    d.child(icon(
                        if self.descending {
                            "arrow-down"
                        } else {
                            "arrow-up"
                        },
                        14.,
                        ACCENT,
                    ))
                });
            header = header.child(self.click(("sort", i), col, Cmd::Sort(sort), cx));
        }
        let mut body = col()
            .flex_1()
            .overflow_hidden()
            .child(tools)
            .child(header.child(div().w(px(48.)).flex_shrink_0()));
        if let Some(err) = &self.monitor_error {
            return body.child(empty("circle-alert", tr::system_unavailable(), err.clone()));
        }
        if !self.ready {
            return body.child(empty("cpu", tr::loading_processes(), ""));
        }
        if self.rows.is_empty() {
            return body.child(empty("search", tr::no_processes(), tr::change_search()));
        }
        let list = uniform_list(
            "process-list",
            self.rows.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| this.rows.get(index).map(|i| this.process_row(*i, cx)))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .size_full();
        body = body.child(self.list_frame(list, &self.scroll, cx));
        body
    }

    fn process_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = &self.sample.processes[index];
        let branch = &self.forest.nodes[index];
        let group = branch.count > 1;
        let folded = branch.folded();
        let key = p.key;
        let on = self.selected == Some(key);
        let muted = if on { ACCENT } else { SECOND };
        let ink = if on { ACCENT } else { INK };
        let tree = self.prefs.process_view != ProcessView::Flat;
        let indent = branch
            .depth
            .min(if self.layout.content < 850. { 3 } else { 6 }) as f32
            * 16.;
        let mut name = grow_cell();
        if tree {
            name = name.pl(px(5. + indent));
            let slot = row()
                .size(px(23.))
                .flex_shrink_0()
                .justify_center()
                .mr(px(4.));
            if group {
                name = name.child(
                    self.click(
                        ("branch", key.pid as usize),
                        slot.rounded(px(5.))
                            .hover(|d| d.bg(SELECT_HOVER.rgb()))
                            .child(icon(
                                if branch.open {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                },
                                15.,
                                if on { ACCENT } else { SECOND },
                            )),
                        Cmd::ToggleBranch(key),
                        cx,
                    ),
                );
            } else if branch.depth > 0 {
                name = name.child(
                    slot.child(
                        div()
                            .mb(px(8.))
                            .size(px(9.))
                            .border_l_1()
                            .border_b_1()
                            .border_color(TREE_LINE.rgb())
                            .rounded_bl(px(3.)),
                    ),
                );
            } else {
                name = name.child(slot);
            }
        }
        name = if group {
            let caption = if folded
                && self.prefs.process_view == ProcessView::Applications
                && tasker::monitor::docker_component(&p.binary)
            {
                "Docker Desktop".to_owned()
            } else {
                p.name.clone()
            };
            name.child(
                row()
                    .flex_1()
                    .gap(px(9.))
                    .overflow_hidden()
                    .child(self.process_icon(p, 20.))
                    .child(label(caption, 14., ink).font_weight(FontWeight::MEDIUM))
                    .child(
                        row()
                            .flex_shrink_0()
                            .justify_center()
                            .min_w(px(22.))
                            .px(px(5.))
                            .h(px(19.))
                            .rounded(px(5.))
                            .bg((if on { BADGE_SELECTED } else { BADGE }).rgb())
                            .child(
                                label(branch.count.to_string(), 11., muted)
                                    .font_weight(FontWeight::MEDIUM),
                            ),
                    ),
            )
        } else {
            name.child(self.process_label(p))
        };
        let mut item = table_row(if self.prefs.compact { 36. } else { 44. }, on).child(name);
        let widths = self.widths();
        let usage = if folded { branch.total } else { p.usage };
        let sockets = if folded { branch.sockets } else { p.sockets };
        for (i, width) in widths.into_iter().enumerate() {
            if width == 0. {
                continue;
            }
            let mut field = cell(width, i != 1);
            let loading = !self.sample.measured;
            let text = match COLUMNS[i] {
                Sort::Pid if folded => "—".into(),
                Sort::Pid => key.pid.to_string(),
                Sort::Owner if folded && self.prefs.process_view == ProcessView::Tree => "—".into(),
                Sort::Owner => p.owner.clone(),
                Sort::Cpu if !loading => {
                    if self.prefs.bars && width >= 132. {
                        field = field.gap(px(10.)).child(bar(
                            (width - 98.).clamp(24., 48.),
                            4.,
                            usage.cpu as f64 / 25.,
                            BAR_FILL,
                        ));
                    }
                    format!("{} %", decimal(usage.cpu as f64, 1))
                }
                Sort::Memory => memory(usage.memory),
                Sort::Gpu => usage
                    .gpu
                    .map(|v| speed(v as f64, "%"))
                    .unwrap_or_else(|| "—".into()),
                Sort::Disk if !loading => io_speed(usage.disk.total()),
                Sort::Read if !loading => io_speed(usage.disk.read),
                Sort::Write if !loading => io_speed(usage.disk.write),
                Sort::Network if self.sample.socket_error.is_none() => usage.network.map_or_else(
                    || tr::connection_count(sockets),
                    |v| speed(mbps(v), tr::megabits_per_sec()),
                ),
                _ => "—".into(),
            };
            field = field.child(
                label(text, 13., if i < 2 { muted } else { ink })
                    .when(i == 2, |d| d.min_w(px(54.)).text_right()),
            );
            item = item.child(field);
        }
        item.child(
            row()
                .w(px(48.))
                .justify_center()
                .flex_shrink_0()
                .child(self.click(
                    ("more", key.pid as usize),
                    button("ellipsis", "", Tone::Plain).size(px(30.)),
                    Cmd::Menu(Popup::Row(key)),
                    cx,
                )),
        )
        .id(("process", key.pid as usize))
        .cursor_pointer()
        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            let cmd = if group && event.click_count() > 1 {
                Cmd::ToggleBranch(key)
            } else if event.click_count() > 1 {
                Cmd::Modal(Modal::Process(key))
            } else {
                Cmd::Select(key)
            };
            this.act(cmd, event.position(), window, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                this.act(Cmd::Menu(Popup::Row(key)), ev.position, window, cx);
            }),
        )
    }

    pub(super) fn selection_bar(&self, p: &Process, cx: &mut Context<Self>) -> Div {
        let tight = self.layout.content < 900.;
        if let Some(b) = self.branch(p.key).filter(|b| b.folded()) {
            return row()
                .h(px(60.))
                .flex_shrink_0()
                .px(px(self.layout.pad))
                .gap(px(12.))
                .border_t_1()
                .border_color(LINE.rgb())
                .child(self.process_label(p).flex_1())
                .child(hint(tr::group_size(b.count)))
                .child(self.click(
                    "expand",
                    button("chevron-down", tr::expand(), Tone::Normal),
                    Cmd::ToggleBranch(p.key),
                    cx,
                ))
                .child(self.click("deselect", button("x", "", Tone::Plain), Cmd::Deselect, cx));
        }
        let mut bar = row()
            .h(px(60.))
            .flex_shrink_0()
            .px(px(self.layout.pad))
            .gap(px(8.))
            .border_t_1()
            .border_color(LINE.rgb())
            .child(self.process_label(p).flex_1())
            .when(!tight, |d| {
                d.child(hint(format!("PID {}", p.key.pid))).child(spacer())
            })
            .child(self.click(
                "view",
                button("info", if tight { "" } else { tr::details() }, Tone::Normal),
                Cmd::Modal(Modal::Process(p.key)),
                cx,
            ))
            .child(self.click(
                "plot",
                button("activity", "", Tone::Normal),
                Cmd::Compare(Some(p.key)),
                cx,
            ));
        if !p.protected {
            let (glyph, text, action) = if p.paused {
                ("play", tr::resume(), ProcessAction::Resume)
            } else {
                ("pause", tr::suspend(), ProcessAction::Suspend)
            };
            bar = bar
                .child(self.click(
                    "suspend",
                    button(glyph, if tight { "" } else { text }, Tone::Normal),
                    Cmd::Modal(Modal::Confirm(Confirm::Process(
                        p.key,
                        p.name.clone(),
                        action,
                    ))),
                    cx,
                ))
                .child(self.click(
                    "terminate",
                    button("circle-stop", tr::end_process(), Tone::Danger),
                    Cmd::Modal(Modal::Confirm(Confirm::Process(
                        p.key,
                        p.name.clone(),
                        ProcessAction::Terminate,
                    ))),
                    cx,
                ));
        } else {
            bar = bar.child(hint(tr::protected()));
        }
        bar.child(self.click("deselect", button("x", "", Tone::Plain), Cmd::Deselect, cx))
    }
}
