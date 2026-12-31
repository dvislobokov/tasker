use super::*;

#[cfg(windows)]
const JOURNAL: &str = "Windows Event Log";
#[cfg(target_os = "linux")]
const JOURNAL: &str = "systemd · journald";
#[cfg(target_os = "macos")]
const JOURNAL: &str = "launchd · Unified Log";

fn service_icon(service: &Service, side: f32) -> Div {
    let name = service.name.trim_end_matches(".service").to_lowercase();
    for (part, icon_name) in [
        ("postgres", "postgres"),
        ("nginx", "nginx"),
        ("redis", "redis"),
        ("docker", "docker"),
        ("chrome", "chrome"),
        ("msedge", "edge"),
    ] {
        if name.contains(part) {
            return logo(icon_name, side);
        }
    }
    let glyph = match name.as_str() {
        "spooler" | "cups" => "printer",
        "sshd" | "ssh" => "terminal",
        "bthserv" | "bluetooth" => "bluetooth",
        "dnscache" | "systemd-resolved" => "globe",
        "networkmanager" | "netman" | "dhcp" => "network",
        "wuauserv" | "waasmedicsvc" => "refresh-cw",
        "windefend" | "mpssvc" | "securityhealthservice" => "shield",
        "audiosrv" | "audioendpointbuilder" | "pipewire" => "volume-2",
        "eventlog" | "systemd-journald" => "scroll-text",
        "power" => "battery-charging",
        "wlansvc" => "wifi",
        "wsearch" => "file-search",
        _ => "cog",
    };
    row()
        .justify_center()
        .size(px(side))
        .flex_shrink_0()
        .child(icon(glyph, side - 2., MUTED))
}
impl Tasker {
    pub(super) fn services_view(&self, cx: &mut Context<Self>) -> Div {
        let tools = toolbar()
            .child(self.tabs(
                &[
                    tr::all(),
                    tr::running_services(),
                    tr::stopped_filter(),
                    tr::errors(),
                ],
                cx,
            ))
            .child(spacer())
            .when(self.layout.content > 790., |d| d.child(hint(JOURNAL)));
        let body = col().flex_1().overflow_hidden().child(tools);
        if let Some(err) = &self.services_error {
            return body.child(empty(
                "circle-alert",
                tr::services_unavailable(),
                err.clone(),
            ));
        }
        if self.rows.is_empty() {
            return body.child(empty(
                "layers",
                if self.services_busy {
                    tr::loading_services()
                } else {
                    tr::no_services()
                },
                "",
            ));
        }
        let compact = self.layout.content < 930.;
        let left = (self.layout.content * 0.43).floor();
        let head = table_header()
            .child(grow_cell().child(tr::service()))
            .child(cell(if compact { 106. } else { 124. }, false).child(tr::status()))
            .when(!compact, |d| d.child(cell(80., true).child("PID")));
        let list = uniform_list(
            "units",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        this.rows.get(index).map(|i| {
                            let s = &this.services[*i];
                            let selected = this.selected_service.as_deref() == Some(&s.name);
                            let name = col()
                                .flex_1()
                                .line_height(px(19.))
                                .child(
                                    clipped(
                                        s.title.clone(),
                                        14.,
                                        if selected { ACCENT } else { INK },
                                    )
                                    .h(px(19.)),
                                )
                                .child(clipped(s.name.clone(), 12., MUTED).h(px(19.)));
                            let item =
                                table_row(if this.prefs.compact { 46. } else { 56. }, selected)
                                    .relative()
                                    .when(selected, |d| {
                                        d.child(
                                            div()
                                                .absolute()
                                                .left_0()
                                                .top_0()
                                                .bottom_0()
                                                .w(px(3.))
                                                .bg(CURVE.rgb()),
                                        )
                                    })
                                    .child(
                                        grow_cell()
                                            .gap(px(12.))
                                            .child(service_icon(s, 20.))
                                            .child(name),
                                    )
                                    .child(
                                        cell(if compact { 106. } else { 124. }, false)
                                            .child(status(s.state)),
                                    )
                                    .when(!compact, |d| {
                                        d.child(cell(80., true).child(label(
                                            s.pid.map_or_else(|| "—".into(), |v| v.to_string()),
                                            13.,
                                            MUTED,
                                        )))
                                    });
                            this.click(("unit", *i), item, Cmd::Service(s.name.clone()), cx)
                        })
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .size_full();
        let left = col()
            .w(px(left))
            .h_full()
            .flex_shrink_0()
            .child(head)
            .child(self.list_frame(list, &self.scroll, cx));
        let mut split = row()
            .flex_1()
            .min_h_0()
            .items_start()
            .gap(px(if compact { 12. } else { 24. }))
            .child(left);
        if let Some(s) = self.selected_unit() {
            split = split.child(self.service_detail(s, cx));
        }
        body.child(split.pb(px(if self.layout.height < 680. { 8. } else { 20. })))
    }
    fn service_detail(&self, s: &Service, cx: &mut Context<Self>) -> Div {
        let tight = self.layout.content < 930.;
        let pad = if tight { 12. } else { 20. };
        let running = matches!(s.state, ServiceState::Running | ServiceState::Paused);
        let mut detail = col()
            .flex_shrink_0()
            .p(px(pad))
            .gap(px(if self.layout.height < 680. { 8. } else { 14. }))
            .child(
                row()
                    .gap(px(12.))
                    .child(service_icon(s, 32.))
                    .child(
                        col()
                            .flex_1()
                            .child(
                                label(s.title.clone(), 17., INK)
                                    .w_full()
                                    .font_weight(FontWeight::MEDIUM)
                                    .line_height(px(23.)),
                            )
                            .child(hint(s.name.clone()).w_full()),
                    )
                    .when(!tight, |d| d.child(status(s.state))),
            );
        if !s.description.is_empty() && self.layout.height > 640. {
            detail = detail.child(self.click(
                "service-description",
                label(s.description.replace(['\r', '\n'], " "), 13., SECOND).w_full(),
                Cmd::Modal(Modal::Service(s.clone())),
                cx,
            ));
        }
        let mut controls = row().gap(px(8.));
        if s.protected {
            controls = controls
                .child(icon("lock", 15., MUTED))
                .child(hint(tr::system_service()));
        } else if s.state == ServiceState::Pending {
            controls = controls.child(hint(tr::updating_state()));
        } else {
            for (action, glyph, text, tone) in if running {
                vec![
                    (
                        ServiceAction::Restart,
                        "refresh-cw",
                        tr::restart(),
                        Tone::Normal,
                    ),
                    (ServiceAction::Stop, "square", tr::stop(), Tone::Danger),
                ]
            } else {
                vec![(ServiceAction::Start, "play", tr::start(), Tone::Normal)]
            } {
                let el = button(
                    glyph,
                    if tight && running && action == ServiceAction::Restart {
                        ""
                    } else {
                        text
                    },
                    tone,
                )
                .h(px(32.));
                controls = controls.child(self.click(
                    glyph,
                    el,
                    Cmd::Modal(Modal::Confirm(Confirm::Service(s.clone(), action))),
                    cx,
                ));
            }
        }
        if let Some(pid) = s.pid {
            controls = controls.child(spacer()).child(
                self.click(
                    "unit-process",
                    row()
                        .gap(px(6.))
                        .child(icon("arrow-up-right", 15., ACCENT))
                        .child(label(format!("PID {pid}"), 13., ACCENT)),
                    Cmd::ToPid(pid),
                    cx,
                ),
            );
        }
        detail = detail.child(controls);
        let start = if cfg!(target_os = "macos") {
            tr::launchd_enabled()
        } else {
            tr::start_at_boot()
        };
        let mut automatic = row()
            .justify_between()
            .gap(px(8.))
            .child(label(start, 13., SECOND));
        if let Some(on) = s.automatic {
            let switch = toggle(on);
            if s.protected {
                automatic = automatic.child(switch.opacity(0.5));
            } else {
                automatic = automatic.child(self.click(
                    "unit-automatic",
                    switch,
                    Cmd::Modal(Modal::Confirm(Confirm::Service(
                        s.clone(),
                        ServiceAction::Automatic(!on),
                    ))),
                    cx,
                ));
            }
        } else {
            automatic = automatic.child(hint("—"));
        }
        let open = self.click(
            "all-events",
            row()
                .w_full()
                .justify_between()
                .child(label(tr::service_logs(), 14., INK).font_weight(FontWeight::MEDIUM))
                .child(icon("arrow-up-right", 16., SECOND)),
            Cmd::Journal(Some(s.clone())),
            cx,
        );
        let level = self.log_level.map_or(tr::all_levels(), Level::label);
        let sub = row()
            .gap(px(10.))
            .justify_between()
            .child(hint(JOURNAL))
            .child(
                self.click(
                    "log-filter",
                    row()
                        .h(px(34.))
                        .gap(px(8.))
                        .px(px(10.))
                        .rounded(px(7.))
                        .border_1()
                        .border_color(EDGE.rgb())
                        .child(label(level, 13., INK))
                        .child(icon("chevron-down", 14., SECOND)),
                    Cmd::Menu(Popup::Level),
                    cx,
                ),
            );
        col()
            .h_full()
            .flex_1()
            .overflow_hidden()
            .border_1()
            .border_color(LINE.rgb())
            .rounded(px(14.))
            .child(detail.child(automatic))
            .child(line())
            .child(
                col()
                    .px(px(pad))
                    .py(px(12.))
                    .gap(px(5.))
                    .flex_shrink_0()
                    .child(open)
                    .child(sub),
            )
            .child(line())
            .child(self.event_list(true, cx))
    }
    fn event_list(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        if let Some(err) = &self.log_error {
            return empty("circle-alert", tr::journal_unavailable(), err.clone());
        }
        let indices = if compact {
            self.events
                .iter()
                .enumerate()
                .filter(|(_, e)| self.log_level.is_none_or(|l| l == e.level))
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        } else {
            self.rows.clone()
        };
        if indices.is_empty() {
            return empty(
                "scroll-text",
                if self.log_busy {
                    tr::loading_logs()
                } else {
                    tr::no_events()
                },
                "",
            );
        }
        let list = uniform_list(
            if compact { "service-log" } else { "events" },
            indices.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        this.events.get(*indices.get(index)?).map(|event| {
                            let message = event.message.replace(['\r', '\n', '\t'], " ");
                            let item =
                                if compact {
                                    table_row(46., false)
                                        .px(px(18.))
                                        .gap(px(10.))
                                        .child(hint(event.time(false)).flex_shrink_0())
                                        .child(dot(level_color(event.level)))
                                        .child(clipped(message, 13., SECOND).flex_1())
                                } else {
                                    let narrow = this.layout.content < 880.;
                                    table_row(if this.prefs.compact { 36. } else { 46. }, false)
                                        .child(
                                            cell(if narrow { 94. } else { 174. }, false)
                                                .child(label(event.time(!narrow), 12., SECOND)),
                                        )
                                        .child(
                                            cell(if narrow { 130. } else { 162. }, false)
                                                .gap(px(8.))
                                                .child(dot(level_color(event.level)))
                                                .child(label(event.level.label(), 12., SECOND)),
                                        )
                                        .child(
                                            cell((this.layout.content * 0.2).round(), false)
                                                .child(clipped(event.source.clone(), 13., INK)),
                                        )
                                        .child(grow_cell().child(clipped(message, 13., SECOND)))
                                };
                            this.click(
                                ("event", index),
                                item,
                                Cmd::Modal(Modal::Log(event.clone())),
                                cx,
                            )
                        })
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(if compact {
            self.log_scroll.clone()
        } else {
            self.scroll.clone()
        })
        .size_full();
        self.list_frame(
            list,
            if compact {
                &self.log_scroll
            } else {
                &self.scroll
            },
            cx,
        )
    }
    pub(super) fn journal(&self, cx: &mut Context<Self>) -> Div {
        let narrow = self.layout.content < 880.;
        let mut tools = toolbar()
            .child(self.tabs(
                &[tr::all(), tr::errors(), tr::warnings(), tr::details()],
                cx,
            ))
            .child(spacer());
        if let Some(unit) = &self.log_filter {
            tools = tools.child(
                self.click(
                    "reset-log-filter",
                    row()
                        .gap(px(8.))
                        .rounded(px(6.))
                        .bg(SELECT.rgb())
                        .h(px(28.))
                        .px(px(8.))
                        .max_w(px(260.))
                        .child(label(unit.title.clone(), 13., ACCENT))
                        .child(icon("x", 14., ACCENT)),
                    Cmd::Journal(None),
                    cx,
                ),
            );
        } else {
            tools = tools.child(self.click(
                "choose-log-source",
                button("chevron-down", tr::all_services(), Tone::Normal).h(px(32.)),
                Cmd::Modal(Modal::Sources),
                cx,
            ));
        }
        let header = table_header()
            .child(cell(if narrow { 94. } else { 174. }, false).child(tr::time()))
            .child(cell(if narrow { 130. } else { 162. }, false).child(tr::level()))
            .child(cell((self.layout.content * 0.2).round(), false).child(tr::source()))
            .child(grow_cell().child(tr::message()));
        col()
            .flex_1()
            .overflow_hidden()
            .child(tools)
            .child(header)
            .child(self.event_list(false, cx))
    }
}

impl Tasker {
    pub(super) fn startup_view(&self, cx: &mut Context<Self>) -> Div {
        let width = self.layout.content;
        let tight = width < if cfg!(windows) { 1010. } else { 810. };
        #[cfg(windows)]
        let tabs = [
            tr::applications(),
            tr::enabled(),
            tr::disabled(),
            tr::startup_scheduler(),
        ];
        #[cfg(not(windows))]
        let tabs = [tr::all(), tr::enabled(), tr::disabled()];
        let tools = toolbar().child(self.tabs(&tabs, cx)).child(spacer()).when(
            !tight && self.tab != 3,
            |d| {
                d.child(hint(if cfg!(windows) {
                    tr::registry_startup()
                } else if cfg!(target_os = "macos") {
                    "LaunchAgents"
                } else {
                    "XDG Autostart"
                }))
            },
        );
        let name_width = (width * 0.28).max(236.).round();
        let source_width = (width * 0.19).max(150.).round();
        let header = table_header()
            .child(cell(name_width, false).child(tr::application()))
            .child(cell(source_width, false).child(tr::source()))
            .child(grow_cell().child(tr::command_path()))
            .child(cell(148., true).child(tr::startup()));
        let unavailable = self
            .startup_unavailable
            .iter()
            .filter(|s| (s.as_str() == tr::startup_scheduler()) == (self.tab == 3))
            .cloned()
            .collect::<Vec<_>>();
        let body = col()
            .flex_1()
            .overflow_hidden()
            .child(tools)
            .when(!unavailable.is_empty(), |d| {
                d.child(
                    row()
                        .gap(px(8.))
                        .pb(px(10.))
                        .child(icon("circle-alert", 14., WARN))
                        .child(label(
                            tr::startup_partial(unavailable.join(", ")),
                            13.,
                            SECOND,
                        )),
                )
            })
            .child(header);
        if let Some(err) = &self.startup_error {
            return body.child(empty(
                "circle-alert",
                tr::startup_unavailable(),
                err.clone(),
            ));
        }
        if self.rows.is_empty() {
            return body.child(empty(
                "rocket",
                if self.startup_busy {
                    tr::loading_startup()
                } else {
                    tr::no_apps()
                },
                "",
            ));
        }
        let list = uniform_list(
            "startup",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        this.rows.get(index).map(|i| {
                            let s = &this.startups[*i];
                            let text = if s.enabled { tr::on() } else { tr::off() };
                            #[cfg(windows)]
                            let known = s.known_state();
                            #[cfg(not(windows))]
                            let known = true;
                            let mut control = cell(148., true).gap(px(10.)).child(label(
                                if known { text } else { tr::unknown() },
                                13.,
                                if known && s.enabled { INK } else { MUTED },
                            ));
                            if s.editable {
                                #[cfg(windows)]
                                if s.may_require_admin() {
                                    control = control.child(icon("shield", 14., MUTED));
                                }
                                control = control.child(this.click(
                                    ("auto", *i),
                                    toggle(s.enabled),
                                    Cmd::Modal(Modal::Confirm(Confirm::Startup(s.clone()))),
                                    cx,
                                ));
                            } else {
                                control = control
                                    .child(icon("lock", 14., MUTED))
                                    .when(known, |d| d.child(toggle(s.enabled).opacity(0.55)));
                            }
                            let name = cell(name_width, false)
                                .gap(px(12.))
                                .child(this.startup_icon(s, 20.))
                                .child(clipped(s.name.clone(), 14., INK).flex_1());
                            #[cfg(windows)]
                            let name = name
                                .when(s.missing_file, |d| d.child(icon("circle-alert", 14., WARN)));
                            let item = table_row(if this.prefs.compact { 40. } else { 52. }, false)
                                .child(name)
                                .child(cell(source_width, false).child(label(
                                    s.source.clone(),
                                    13.,
                                    SECOND,
                                )))
                                .child(grow_cell().child(clipped(s.command.clone(), 13., MUTED)))
                                .child(control);
                            this.click(
                                ("auto-row", *i),
                                item,
                                Cmd::Modal(Modal::Startup(s.clone())),
                                cx,
                            )
                        })
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .size_full();
        body.child(self.list_frame(list, &self.scroll, cx))
    }

    fn process_traffic(&self, cx: &mut Context<Self>) -> Div {
        let width = (self.layout.content * 0.16).clamp(118., 180.);
        let mut panel = col().flex_1().overflow_hidden();
        let detailed = self.layout.content >= 810.;
        #[cfg(windows)]
        if self.tcp.is_some() || self.sample.transfer_warning == Some(tr::tcp_admin()) {
            let (title, action) = if self.tcp.is_some() {
                (tr::tcp_disable(), Cmd::StopTcp)
            } else {
                (
                    tr::tcp_enable(),
                    Cmd::Modal(Modal::Confirm(Confirm::EnableTcp)),
                )
            };
            panel = panel.child(
                row()
                    .gap(px(14.))
                    .mb(px(12.))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(SECOND.rgb())
                            .child(if self.tcp.is_some() {
                                tr::traffic_tcp()
                            } else {
                                tr::tcp_admin()
                            }),
                    )
                    .child(self.click(
                        "tcp-access",
                        button("shield", title, Tone::Normal),
                        action,
                        cx,
                    )),
            );
        }
        let mut head = table_header()
            .child(grow_cell().child(tr::application()))
            .child(cell(84., true).child("PID"));
        if detailed {
            head = head.child(cell(width, true).child(tr::connections()));
        }
        for title in [tr::receive(), tr::send(), tr::network()] {
            head = head.child(cell(width, true).child(title));
        }
        panel = panel.child(head);
        if self.rows.is_empty() {
            if !self.query.is_empty() {
                return panel.child(empty("search", tr::no_results(), tr::change_search()));
            }
            let message = self
                .sample
                .socket_error
                .as_deref()
                .or(self
                    .sample
                    .transfer_warning
                    .filter(|&s| s != tr::tcp_admin()))
                .unwrap_or(if cfg!(target_os = "macos") {
                    tr::collecting()
                } else {
                    tr::traffic_tcp()
                });
            return panel.child(empty("network", tr::traffic_pending(), message.to_owned()));
        }
        let list = uniform_list(
            "network-processes",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|row| {
                        let p = this.sample.processes.get(*this.rows.get(row)?)?;
                        let rate = this.sample.transfers.get(&p.key)?;
                        let mut item = table_row(if this.prefs.compact { 36. } else { 44. }, false)
                            .child(grow_cell().child(this.process_label(p)))
                            .child(cell(84., true).child(hint(p.key.pid.to_string())));
                        if detailed {
                            item = item.child(cell(width, true).child(hint(p.sockets.to_string())));
                        }
                        for value in [rate.received, rate.sent, rate.received + rate.sent] {
                            item = item.child(cell(width, true).child(label(
                                io_speed(value),
                                13.,
                                INK,
                            )));
                        }
                        Some(this.click(
                            ("traffic-row", p.key.pid as usize),
                            item,
                            Cmd::Modal(Modal::Process(p.key)),
                            cx,
                        ))
                    })
                    .collect::<Vec<_>>()
            }),
        );
        let list = list.track_scroll(self.scroll.clone()).size_full();
        panel = panel.child(self.list_frame(list, &self.scroll, cx));
        if let Some(warning) = self.sample.transfer_warning {
            if warning != tr::tcp_admin() {
                panel = panel.child(hint(warning).my(px(6.)));
            }
        } else if !cfg!(target_os = "macos") {
            panel = panel.child(hint(tr::traffic_tcp()).my(px(6.)));
        }
        panel
    }

    pub(super) fn network(&self, cx: &mut Context<Self>) -> Div {
        let w = self.layout.content;
        let compact = w < 925.;
        let (rx, tx) = self.sample.traffic();
        let mut stats = row()
            .h(px(74.))
            .w_full()
            .gap(px(if compact { 16. } else { 25. }))
            .px(px(20.))
            .flex_shrink_0()
            .mb(px(16.))
            .rounded(px(12.))
            .border_1()
            .border_color(LINE.rgb());
        for (glyph, name, value) in [
            ("arrow-down-left", tr::receive(), rx),
            ("arrow-up-right", tr::send(), tx),
        ] {
            let rate = if self.sample.usage.network.is_some() && self.sample.measured {
                speed(mbps(value), tr::megabits_per_sec())
            } else {
                "—".into()
            };
            stats = stats
                .child(
                    col()
                        .gap(px(3.))
                        .flex_1()
                        .child(
                            row()
                                .gap(px(6.))
                                .child(icon(glyph, 14., ACCENT))
                                .child(hint(name)),
                        )
                        .child(
                            label(rate, 19., INK)
                                .w_full()
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(px(25.)),
                        ),
                )
                .child(vline(36.));
        }
        let active = self.sample.interfaces.first();
        let adapter = active.map_or_else(|| tr::no_interfaces().into(), |n| n.name.clone());
        stats = stats.child(
            col()
                .flex_1()
                .gap(px(3.))
                .child(label(adapter, 13., INK).w_full())
                .child(hint(active.map(|n| n.address.clone()).unwrap_or_default()).w_full()),
        );
        stats = stats.child(self.click(
            "network-graph",
            button(
                "activity",
                if compact { "" } else { tr::network_graph() },
                Tone::Normal,
            ),
            Cmd::NetworkGraph,
            cx,
        ));
        let names: &[&str] = if self.socket_pid.is_some() {
            &[tr::all(), "TCP", "UDP"]
        } else {
            &[tr::all(), "TCP", "UDP", tr::interfaces(), tr::processes()]
        };
        let mut tools = toolbar().child(self.tabs(names, cx)).child(spacer());
        if let Some(key) = self.socket_pid {
            let name = self
                .sample
                .process(key)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| tr::ended().into());
            tools = tools.child(
                self.click(
                    "clear-owner",
                    row()
                        .h(px(30.))
                        .rounded(px(6.))
                        .px(px(8.))
                        .gap(px(8.))
                        .bg(SELECT.rgb())
                        .child(label(format!("{name} · PID {}", key.pid), 13., ACCENT))
                        .child(icon("x", 14., ACCENT)),
                    Cmd::Go(Page::Network),
                    cx,
                ),
            );
        } else if !compact && self.tab != 4 {
            tools = tools.child(hint(tr::socket_families()));
        }
        if self.tab == 4 {
            return col()
                .flex_1()
                .overflow_hidden()
                .child(stats)
                .child(tools)
                .child(self.process_traffic(cx));
        }
        if self.tab == 3 {
            let width = (w * 0.15).round().max(112.);
            let mut header = table_header().child(grow_cell().child(tr::interface_address()));
            for name in [tr::receive(), tr::send(), tr::received(), tr::sent()] {
                header = header.child(cell(width, true).child(name));
            }
            let mut rows = col().id("network-devices").flex_1().overflow_y_scroll();
            for &i in &self.rows {
                let n = &self.sample.interfaces[i];
                let address = if n.address.is_empty() {
                    tr::no_ip()
                } else {
                    &n.address
                };
                let mut item = table_row(58., false).child(
                    grow_cell()
                        .gap(px(12.))
                        .child(icon("network", 18., MUTED))
                        .child(
                            col()
                                .flex_1()
                                .child(label(n.name.clone(), 14., INK).w_full())
                                .child(hint(address.to_string()).w_full()),
                        ),
                );
                for value in [
                    speed(mbps(n.received), tr::megabits_per_sec()),
                    speed(mbps(n.sent), tr::megabits_per_sec()),
                    memory(n.total_received),
                    memory(n.total_sent),
                ] {
                    item = item.child(cell(width, true).child(label(value, 13., INK)));
                }
                rows = rows.child(item);
            }
            return col()
                .flex_1()
                .overflow_hidden()
                .child(stats)
                .child(tools)
                .child(header)
                .when(self.rows.is_empty(), |d| {
                    d.child(empty("network", tr::no_interfaces_found(), ""))
                })
                .when(!self.rows.is_empty(), |d| d.child(rows));
        }
        let name = (w * 0.22).round();
        let addr = ((w - name - if compact { 176. } else { 306. }) / 2.).floor();
        let head = table_header()
            .child(cell(name, false).child(tr::application()))
            .child(cell(78., true).child("PID"))
            .child(cell(98., false).child(tr::protocol()))
            .child(cell(addr, false).child(tr::local_address()))
            .child(cell(addr, false).child(tr::remote_address()))
            .when(!compact, |d| d.child(grow_cell().child(tr::status())));
        let body = col()
            .flex_1()
            .overflow_hidden()
            .child(stats)
            .child(tools)
            .child(head);
        if let Some(err) = &self.sample.socket_error {
            return body.child(empty(
                "circle-alert",
                tr::connections_unavailable(),
                err.clone(),
            ));
        }
        if self.rows.is_empty() {
            return body.child(empty("network", tr::no_connections(), ""));
        }
        let list = uniform_list(
            "sockets",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        this.rows.get(index).map(|i| {
                            let s = &this.sample.sockets[*i];
                            let mut owner = cell(name, false);
                            if let Some(p) = s.pid.and_then(|pid| this.sample.by_pid(pid)) {
                                owner = owner.child(this.click(
                                    ("socket-pid", *i),
                                    this.process_label(p).hover(|d| d.underline()),
                                    Cmd::ToPid(p.key.pid),
                                    cx,
                                ));
                            } else {
                                owner = owner.child(hint("—"));
                            }
                            let item = table_row(if this.prefs.compact { 36. } else { 44. }, false)
                                .child(owner)
                                .child(cell(78., true).child(label(
                                    s.pid.map_or_else(|| "—".into(), |pid| pid.to_string()),
                                    13.,
                                    SECOND,
                                )))
                                .child(cell(98., false).child(label(s.protocol, 13., SECOND)))
                                .child(cell(addr, false).child(label(s.local.clone(), 13., INK)))
                                .child(cell(addr, false).child(label(
                                    s.remote.clone().unwrap_or_else(|| "—".into()),
                                    13.,
                                    INK,
                                )))
                                .when(!compact, |d| {
                                    d.child(
                                        grow_cell()
                                            .gap(px(6.))
                                            .child(dot(if s.connected { OK } else { IDLE }))
                                            .child(label(s.state.clone(), 12., SECOND)),
                                    )
                                });
                            this.click(
                                ("connection", *i),
                                item,
                                Cmd::Modal(Modal::Connection(s.clone())),
                                cx,
                            )
                        })
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .size_full();
        body.child(self.list_frame(list, &self.scroll, cx))
    }
}
