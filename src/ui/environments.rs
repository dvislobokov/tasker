use super::*;
use tasker::{
    environments::{self as env, Environment, Inventory},
    worker::Response,
};

#[derive(Default)]
pub(super) struct Environments {
    pub backend: Backend,
    pub inventory: Inventory,
    error: Option<String>,
    last_fetch: Option<Instant>,
    pending: Option<Task<()>>,
    details: Option<Response<env::Details>>,
    inspection: Option<Task<()>>,
}

impl Environments {
    pub fn new(backend: Backend) -> Self {
        Self {
            backend,
            ..Default::default()
        }
    }

    pub fn due(&self) -> bool {
        self.pending.is_none()
            && self.error.is_none()
            && self
                .last_fetch
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(10))
    }

    pub fn clear_details(&mut self) {
        self.inspection = None;
        self.details = None;
    }

    fn item(&self, id: &str) -> Option<&Environment> {
        self.inventory.entries.iter().find(|e| e.id == id)
    }
}

fn caption(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(19.))
        .text_color(SECOND.rgb())
        .child(text.into())
}

impl Tasker {
    pub(super) fn fetch_environments(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.environments;
        if state.pending.is_some() {
            return;
        }
        let backend = state.backend;
        let work = cx
            .background_executor()
            .spawn(async move { env::list(backend).map_err(|e| format!("{e:#}")) });
        state.pending = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                let state = &mut this.environments;
                if state.backend != backend {
                    return;
                }
                state.pending = None;
                state.last_fetch = Some(Instant::now());
                match result {
                    Ok(inventory) => {
                        state.inventory = inventory;
                        state.error = None;
                    }
                    Err(e) => {
                        state.inventory = Inventory::default();
                        state.error = Some(e);
                    }
                }
                if this.page == Page::Environments {
                    this.rebuild();
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn inspect_environment(&mut self, id: &str, cx: &mut Context<Self>) {
        let state = &mut self.environments;
        state.clear_details();
        let Some(item) = state.item(id).filter(|e| e.running()).cloned() else {
            return;
        };
        let work = cx
            .background_executor()
            .spawn(async move { env::details(&item).map_err(|e| format!("{e:#}")) });
        let id = id.to_owned();
        state.inspection = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                if matches!(&this.modal, Some(Modal::Environment(active)) if *active == id) {
                    this.environments.details = Some(result);
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn environments_view(&self, cx: &mut Context<Self>) -> Div {
        let state = &self.environments;
        let docker = state.backend == Backend::Docker;
        let mut tools = toolbar();
        for (i, &(backend, title)) in Backend::ALL.iter().enumerate() {
            let active = state.backend == backend;
            let tab = row()
                .gap(px(8.))
                .h(px(32.))
                .px(px(12.))
                .rounded(px(8.))
                .when(active, |d| d.bg(TAB_ACTIVE.rgb()))
                .when(!active, |d| d.hover(|h| h.bg(RAIL.rgb())))
                .child(app_icon(
                    if backend == Backend::Docker {
                        "docker"
                    } else {
                        "wsl"
                    },
                    18.,
                ))
                .child(label(title, 13., if active { INK } else { SECOND }));
            tools = tools.child(self.click(("backend", i), tab, Cmd::Backend(backend), cx));
        }
        tools = tools.child(spacer());
        if state.pending.is_some() {
            tools = tools.child(hint(tr::working()));
        } else if state.inventory.stats_missing {
            tools = tools.child(hint(tr::docker_stats_missing()));
        }
        let mut panel = col().flex_1().overflow_hidden().child(tools);
        if let Some(err) = &state.error {
            let (title, help) = if docker {
                (tr::docker_unavailable(), tr::docker_help())
            } else {
                (tr::wsl_unavailable(), tr::wsl_help())
            };
            return panel.child(empty("component", title, format!("{help}\n\n{err}")));
        }
        if self.rows.is_empty() {
            let (title, help) = if state.pending.is_some() {
                (tr::working(), "")
            } else if !self.query.is_empty() {
                (tr::no_results(), tr::change_search())
            } else if docker {
                (tr::docker_empty(), "")
            } else {
                (tr::wsl_empty(), "")
            };
            return panel.child(empty("component", title, help));
        }
        let wide = self.layout.content >= 890.;
        let mut header = table_header().child(grow_cell().child(if docker {
            tr::container()
        } else {
            tr::distribution()
        }));
        if docker {
            if wide {
                header = header.child(cell(210., false).child(tr::ports()));
            }
            header = header
                .child(cell(90., true).child(tr::cpu()))
                .child(cell(122., true).child(tr::memory()));
        } else {
            panel = panel.child(hint(tr::wsl_help()).mb(px(12.)));
        }
        header = header.child(cell(172., false).child(tr::status()));
        let list = uniform_list(
            "environments",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| {
                        let i = *this.rows.get(index)?;
                        let item = this.environments.inventory.entries.get(i)?;
                        let mut title = col().flex_1().child(clipped(item.name.clone(), 14., INK));
                        if docker {
                            let description = if item.project.is_empty() {
                                item.image.clone()
                            } else {
                                format!("{}  ·  {}", item.project, item.image)
                            };
                            title = title.child(clipped(description, 12., MUTED));
                        }
                        let mut r = table_row(if docker { 60. } else { 48. }, false).child(
                            grow_cell()
                                .gap(px(12.))
                                .child(app_icon(if docker { "docker" } else { "wsl" }, 21.))
                                .child(title),
                        );
                        if docker {
                            if wide {
                                r = r.child(cell(210., false).child(clipped(
                                    item.ports.clone(),
                                    12.,
                                    SECOND,
                                )));
                            }
                            r = r
                                .child(cell(90., true).child(label(
                                    item.cpu.clone().unwrap_or_else(|| "—".into()),
                                    13.,
                                    INK,
                                )))
                                .child(cell(122., true).child(label(
                                    item.memory.clone().unwrap_or_else(|| "—".into()),
                                    13.,
                                    INK,
                                )));
                        }
                        r = r.child(
                            cell(172., false)
                                .gap(px(8.))
                                .child(dot(if item.running() { OK } else { IDLE }))
                                .child(clipped(item.status.clone(), 12., SECOND).flex_1())
                                .child(icon("arrow-up-right", 14., MUTED)),
                        );
                        Some(this.click(
                            ("environment", i),
                            r,
                            Cmd::Modal(Modal::Environment(item.id.clone())),
                            cx,
                        ))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .size_full();
        panel
            .child(header)
            .child(self.list_frame(list, &self.scroll, cx))
    }

    pub(super) fn environment_detail(&self, id: &str, cx: &mut Context<Self>) -> Div {
        let state = &self.environments;
        let Some(item) = state.item(id) else {
            return caption(tr::no_data());
        };
        let docker = item.backend == Backend::Docker;
        let mut body = col().child(
            row()
                .gap(px(12.))
                .child(app_icon(if docker { "docker" } else { "wsl" }, 25.))
                .child(heading(item.name.clone()))
                .child(spacer())
                .child(hint(item.status.clone())),
        );
        if docker {
            body = body.child(info_row(tr::container_image(), item.image.clone()));
            if !item.project.is_empty() {
                body = body.child(info_row(tr::container_project(), item.project.clone()));
            }
            if !item.ports.is_empty() {
                body = body
                    .child(hint(tr::ports()).mt(px(8.)))
                    .child(caption(item.ports.clone()));
            }
        }
        let mut actions = row().gap(px(8.)).my(px(14.));
        if item.running() {
            actions = actions.child(self.click(
                "env-detail-refresh",
                button("refresh-cw", tr::refresh(), Tone::Normal),
                Cmd::Modal(Modal::Environment(id.to_string())),
                cx,
            ));
        }
        if docker {
            let confirm = |op| {
                Cmd::Modal(Modal::Confirm(Confirm::Container(
                    id.to_string(),
                    item.name.clone(),
                    op,
                )))
            };
            actions = actions.child(spacer());
            if item.running() {
                actions = actions
                    .child(self.click(
                        "restart-container",
                        button("refresh-cw", tr::restart(), Tone::Normal),
                        confirm(Operation::Restart),
                        cx,
                    ))
                    .child(self.click(
                        "stop-container",
                        button("circle-stop", tr::stop(), Tone::Danger),
                        confirm(Operation::Stop),
                        cx,
                    ));
            } else if matches!(item.state.as_str(), "exited" | "created") {
                actions = actions.child(self.click(
                    "start-container",
                    button("play", tr::start(), Tone::Primary),
                    confirm(Operation::Start),
                    cx,
                ));
            }
        }
        body = body.child(actions);
        if !item.running() {
            return if docker {
                body
            } else {
                body.child(caption(tr::wsl_stopped()))
            };
        }
        let details = match &state.details {
            Some(Ok(details)) => details,
            Some(Err(message)) => return body.child(caption(message.clone())),
            None => return body.child(hint(tr::working())),
        };
        if !docker {
            body = body.child(hint(tr::listening_ports()).mb(px(4.)));
            if let Some(ports) = details.listeners.as_ref().filter(|v| !v.is_empty()) {
                let list = uniform_list(
                    "guest-ports",
                    ports.len(),
                    cx.processor(|this, range: std::ops::Range<usize>, _, _| {
                        let ports = this
                            .environments
                            .details
                            .as_ref()
                            .and_then(|r| r.as_ref().ok())
                            .and_then(|d| d.listeners.as_ref());
                        range
                            .filter_map(|index| {
                                Some(clipped(ports?.get(index)?.clone(), 13., SECOND))
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .h(px((ports.len().min(4) * 20) as f32))
                .w_full()
                .flex_shrink_0();
                body = body.child(list);
            } else {
                body = body.child(caption(if details.listeners.is_none() {
                    tr::no_data()
                } else {
                    "—"
                }));
            }
            body = body.child(div().h(px(12.)).flex_shrink_0());
        }
        body = body
            .child(hint(tr::environment_snapshot()).mb(px(8.)))
            .child(
                table_header()
                    .child(grow_cell().child(tr::process_name()))
                    .child(cell(86., true).child("PID"))
                    .child(cell(94., true).child(tr::cpu()))
                    .child(cell(120., true).child(tr::memory())),
            );
        let list = uniform_list(
            "guest-processes",
            details.processes.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, _| {
                let data = this
                    .environments
                    .details
                    .as_ref()
                    .and_then(|r| r.as_ref().ok());
                range
                    .filter_map(|i| {
                        let p = data?.processes.get(i)?;
                        Some(
                            table_row(46., false)
                                .child(
                                    grow_cell().child(
                                        col()
                                            .flex_1()
                                            .child(clipped(p.name.clone(), 13., INK))
                                            .child(clipped(p.owner.clone(), 12., MUTED)),
                                    ),
                                )
                                .child(cell(86., true).child(hint(p.pid.to_string())))
                                .child(
                                    cell(94., true).child(label(
                                        p.cpu
                                            .map(|v| format!("{} %", decimal(v as f64, 1)))
                                            .unwrap_or_else(|| "—".into()),
                                        13.,
                                        INK,
                                    )),
                                )
                                .child(cell(120., true).child(label(memory(p.memory), 13., INK))),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .h(px((details.processes.len().min(6) * 46) as f32))
        .w_full()
        .flex_shrink_0();
        body.child(list)
    }
}
