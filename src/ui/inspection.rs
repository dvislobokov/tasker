use super::*;
use std::path::PathBuf;
use tasker::{inspect, thermal, worker::Response};

#[derive(Default)]
pub(super) struct Inspection {
    // Dropping the task cancels delivery when a different dialog replaces it.
    pending: Option<Task<()>>,
    details: Option<Response<inspect::Details>>,
    pub show_arguments: bool,
    path: Option<PathBuf>,
    holders: Option<Response<inspect::FileUsers>>,
    identities: std::collections::HashMap<u32, ProcessKey>,
    sensors: Option<Vec<thermal::Sensor>>,
    last_read: Option<Instant>,
}

fn note(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(MUTED.rgb())
        .child(text.into())
}

impl Tasker {
    pub(super) fn inspect_process(&mut self, key: ProcessKey, cx: &mut Context<Self>) {
        let task = cx
            .background_executor()
            .spawn(async move { inspect::details(key).map_err(|error| error.to_string()) });
        self.inspection.pending = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if matches!(this.modal, Some(Modal::Process(active)) if active == key) {
                    this.inspection.details = Some(result);
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn extra_details(&self, p: &Process, cx: &mut Context<Self>) -> Div {
        let mut panel = col().flex_shrink_0();
        let data = self.inspection.details.as_ref();
        if let Some(Ok(details)) = data {
            if let Some(started) = chrono::DateTime::from_timestamp(details.started as i64, 0) {
                panel = panel.child(
                    info_row(
                        tr::process_started(),
                        started
                            .with_timezone(&chrono::Local)
                            .format("%Y-%m-%d  %H:%M:%S")
                            .to_string(),
                    )
                    .h(px(36.)),
                );
            }
            if details.virtual_memory != 0 {
                panel = panel.child(
                    info_row(tr::virtual_memory(), memory(details.virtual_memory)).h(px(36.)),
                );
            }
        }
        if let Some(path) = &p.exe {
            panel = panel.child(self.copy_detail(
                "copy-path",
                tr::file_path(),
                path.to_string_lossy().to_string(),
                cx,
            ));
        }
        let details = match data {
            None => return panel.child(hint(tr::working()).mt(px(10.))),
            Some(Err(message)) => return panel.child(note(message.clone()).mt(px(10.))),
            Some(Ok(details)) => details,
        };
        if let Some(dir) = &details.cwd {
            panel = panel.child(self.copy_detail(
                "copy-cwd",
                tr::working_directory(),
                dir.to_string_lossy().to_string(),
                cx,
            ));
        }
        if let Some(command) = &details.command {
            panel = if self.inspection.show_arguments {
                panel.child(self.copy_detail(
                    "copy-command",
                    tr::command_line(),
                    command.clone(),
                    cx,
                ))
            } else {
                panel.child(
                    row()
                        .justify_between()
                        .mt(px(8.))
                        .child(hint(tr::command_line()))
                        .child(self.click(
                            "reveal-command",
                            button("terminal", tr::show_command(), Tone::Link),
                            Cmd::ShowArguments,
                            cx,
                        )),
                )
            };
        }
        panel
    }

    pub(super) fn copy_detail(
        &self,
        id: &'static str,
        title: &'static str,
        text: String,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.click(
            id,
            col()
                .mt(px(10.))
                .gap(px(4.))
                .child(
                    row()
                        .justify_between()
                        .child(hint(title))
                        .child(icon("copy", 14., MUTED)),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(SECOND.rgb())
                        .child(text.clone()),
                ),
            Cmd::Copy(text),
            cx,
        )
    }

    pub(super) fn drop_file(
        &mut self,
        files: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.modal, None | Some(Modal::FileUsers)) {
            return;
        }
        cx.stop_propagation();
        if let [path] = files.paths() {
            self.act(Cmd::InspectFile(path.clone()), Point::default(), window, cx);
        } else {
            self.report(tr::choose_file(), true, cx);
        }
    }

    pub(super) fn choose_file(&self, cx: &mut Context<Self>) {
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr::choose().into()),
        });
        cx.spawn(async move |this, cx| {
            let result = response.await;
            let _ = this.update(cx, |this, cx| {
                if !matches!(this.modal, Some(Modal::FileUsers)) {
                    return;
                }
                match result {
                    Ok(Ok(Some(mut paths))) => {
                        if let Some(path) = paths.pop() {
                            this.inspect_file(path, cx);
                        }
                    }
                    Ok(Err(err)) => this.report(err.to_string(), true, cx),
                    _ => {}
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn inspect_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.program.update(cx, |field, cx| {
            field.placeholder = tr::file_path().into();
            field.set(path.to_string_lossy().to_string(), cx);
        });
        self.inspection = Inspection {
            path: Some(path.clone()),
            identities: self
                .sample
                .processes
                .iter()
                .map(|p| (p.key.pid, p.key))
                .collect(),
            ..Default::default()
        };
        let task = cx
            .background_executor()
            .spawn(async move { inspect::file_users(&path).map_err(|e| e.to_string()) });
        self.inspection.pending = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if matches!(this.modal, Some(Modal::FileUsers)) {
                    this.inspection.holders = Some(result);
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn file_users_view(&self, cx: &mut Context<Self>) -> Div {
        let state = &self.inspection;
        let input = row()
            .h(px(36.))
            .flex_1()
            .px(px(10.))
            .border_1()
            .border_color(EDGE.rgb())
            .rounded(px(7.))
            .child(div().h(px(20.)).flex_1().child(self.program.clone()));
        let mut controls = row().gap(px(8.)).child(input).child(self.click(
            "pick-file",
            button("folder", tr::choose(), Tone::Normal),
            Cmd::ChooseFile,
            cx,
        ));
        if let Some(path) = &state.path {
            if state.holders.is_some() {
                controls = controls.child(self.click(
                    "rescan-file",
                    button("refresh-cw", tr::refresh(), Tone::Primary),
                    Cmd::InspectFile(path.clone()),
                    cx,
                ));
            }
        } else {
            controls = controls.child(self.click(
                "lookup-file",
                button("search", tr::search(), Tone::Primary),
                Cmd::LookupFile,
                cx,
            ));
        }
        let mut body = col()
            .gap(px(12.))
            .child(note(tr::file_prompt()))
            .child(controls);
        match &state.holders {
            None if state.path.is_some() => body = body.child(hint(tr::working())),
            None => {}
            Some(Err(message)) => body = body.child(note(message.clone()).text_color(RED.rgb())),
            Some(Ok(result)) => {
                if result.pids.is_empty() {
                    body = body.child(note(tr::no_file_users()));
                }
                for &pid in &result.pids {
                    let p = state
                        .identities
                        .get(&pid)
                        .filter(|key| result.matches(**key))
                        .and_then(|key| self.sample.process(*key));
                    let item = row().gap(px(10.)).h(px(38.)).rounded(px(7.)).px(px(8.));
                    if let Some(p) = p {
                        body = body.child(
                            self.click(
                                ("file-owner", pid as usize),
                                item.hover(|d| d.bg(HOVER.rgb()))
                                    .child(self.process_label(p))
                                    .child(hint(format!("PID {pid}")))
                                    .child(icon("arrow-up-right", 15., MUTED)),
                                Cmd::Modal(Modal::Process(p.key)),
                                cx,
                            ),
                        );
                    } else {
                        body = body.child(item.child(hint(format!(
                            "PID {pid}  ·  {}",
                            tr::process_inaccessible()
                        ))));
                    }
                }
                if result.limited {
                    body = body.child(hint(tr::limited_access()).text_color(WARN.rgb()));
                }
                body = body.child(note(tr::file_limit()));
            }
        }
        body
    }

    pub(super) fn refresh_temperatures(&mut self, force: bool, cx: &mut Context<Self>) {
        if !force
            && (self.inspection.pending.is_some()
                || self
                    .inspection
                    .last_read
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(5)))
        {
            return;
        }
        let gpus = self
            .sample
            .gpus
            .iter()
            .map(|g| (g.id, g.name.clone()))
            .collect::<Vec<_>>();
        let task = cx
            .background_executor()
            .spawn(async move { thermal::read(&gpus) });
        self.inspection.pending = Some(cx.spawn(async move |this, cx| {
            let readings = task.await;
            let _ = this.update(cx, |this, cx| {
                if matches!(this.modal, Some(Modal::Temperatures)) {
                    this.inspection.last_read = Some(Instant::now());
                    this.inspection.sensors = Some(readings);
                    this.inspection.pending = None;
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn temperatures_view(&self) -> Div {
        let Some(sensors) = &self.inspection.sensors else {
            return col().child(hint(tr::collecting()));
        };
        let mut body = col();
        if sensors.is_empty() {
            body = body.child(note(tr::no_sensors()).text_color(INK.rgb()));
        }
        for sensor in sensors {
            let critical = sensor.critical.is_some_and(|limit| sensor.celsius >= limit);
            body = body.child(
                row()
                    .gap(px(10.))
                    .h(px(40.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(LINE.rgb())
                    .child(clipped(sensor.label.clone(), 13., INK).flex_1())
                    .when_some(sensor.critical, |r, limit| {
                        r.child(hint(tr::sensor_critical(decimal(limit as f64, 0))))
                    })
                    .child(
                        label(
                            format!("{} °C", decimal(sensor.celsius as f64, 1)),
                            14.,
                            if critical { RED } else { ACCENT },
                        )
                        .font_weight(FontWeight::MEDIUM),
                    ),
            );
        }
        body.child(note(tr::sensor_source()).mt(px(14.)))
    }
}
