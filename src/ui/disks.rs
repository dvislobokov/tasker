use super::*;

pub(super) const WRITE_CURVE: u32 = 0x0b947e;

fn health(drive: &Drive) -> Div {
    let color = match drive.health {
        Some(DriveHealth::Healthy) => OK,
        Some(DriveHealth::Warning) => WARN,
        Some(DriveHealth::Failed | DriveHealth::Offline) => RED,
        None => MUTED,
    };
    row()
        .gap(px(6.))
        .flex_shrink_0()
        .child(dot(color))
        .child(label(
            drive.health.map(DriveHealth::label).unwrap_or("Нет данных"),
            12.,
            color,
        ))
}

fn activity(drive: &Drive) -> String {
    drive
        .busy
        .map(|v| speed(v, "%"))
        .unwrap_or_else(|| "—".into())
}

impl Tasker {
    pub(super) fn disk_rates(&self) -> Option<IoRates> {
        if let Some(key) = self.comparison {
            Some(self.sample.process(key)?.usage.disk)
        } else if let Some(id) = self.drive {
            self.sample.drives.iter().find(|d| d.id == id)?.rates
        } else {
            Some(self.sample.usage.disk)
        }
    }

    pub(super) fn drive_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut tabs = row().w_full().flex_wrap().mt(px(12.)).gap(px(6.));
        for (i, drive) in std::iter::once(None)
            .chain(self.sample.drives.iter().map(Some))
            .enumerate()
        {
            let id = drive.map(|d| d.id);
            let active = self.comparison.is_none() && self.drive == id;
            let color = if active { ACCENT } else { SECOND };
            let name = drive
                .map(|d| d.label.to_owned())
                .unwrap_or_else(|| "Все диски".to_owned());
            let item = row()
                .h(px(32.))
                .gap(px(9.))
                .px(px(10.))
                .rounded(px(7.))
                .when(active, |d| d.bg(rgb(SELECT)))
                .when(!active, |d| d.hover(|d| d.bg(rgb(RAIL))))
                .child(label(name, 12., color).font_weight(FontWeight::MEDIUM))
                .when_some(drive.filter(|d| d.busy.is_some()), |d, disk| {
                    d.child(label(activity(disk), 12., color))
                });
            tabs = tabs.child(self.click(("drive", i), item, Cmd::Drive(id), cx));
        }
        tabs
    }

    pub(super) fn disk_legend(&self, collecting: bool, cx: &mut Context<Self>) -> Div {
        let rates = self.disk_rates();
        let mut legend = row().mt(px(10.)).gap(px(8.));
        for (caption, color, value) in [
            ("Чтение", CURVE, rates.map(|io| io.read)),
            ("Запись", WRITE_CURVE, rates.map(|io| io.write)),
        ] {
            legend = legend
                .child(div().w(px(16.)).h(px(3.)).rounded_full().bg(rgb(color)))
                .child(
                    label(
                        format!(
                            "{caption}  {}",
                            value.map(io_speed).unwrap_or_else(|| "—".into())
                        ),
                        12.,
                        SECOND,
                    )
                    .mr(px(10.)),
                );
        }
        if let Some(key) = self.comparison {
            let name = self
                .sample
                .process(key)
                .map(|p| format!("{} · PID {}", p.name, key.pid))
                .unwrap_or_else(|| format!("PID {} · завершён", key.pid));
            legend = legend.child(label(name, 12., INK)).child(self.click(
                "reset-disk-process",
                row().child(icon("x", 14., SECOND)),
                Cmd::Compare(None),
                cx,
            ));
        } else if !self.sample.device_io && self.drive.is_none() {
            legend = legend.child(hint("Ввод-вывод процессов"));
        }
        if collecting && rates.is_some() {
            legend = legend.child(spacer()).child(hint("Сбор данных…"));
        }
        legend
    }

    pub(super) fn disk_stats(&self, cx: &mut Context<Self>) -> Div {
        let mut stats = col()
            .flex_1()
            .child(row().h(px(42.)).child(heading("Состояние дисков")));
        if self.sample.drives.is_empty() {
            return stats.child(hint("Нет сведений о накопителях"));
        }
        let width =
            (self.layout.content - (self.layout.content * 0.55 - 14.).round() - 40.).max(120.);
        for (index, drive) in self.sample.drives.iter().enumerate() {
            if self.drive.is_some_and(|id| id != drive.id) {
                continue;
            }
            let mut item = col()
                .w_full()
                .px(px(8.))
                .py(px(8.))
                .gap(px(7.))
                .rounded(px(7.))
                .hover(|d| d.bg(rgb(RAIL)))
                .child(
                    row()
                        .gap(px(8.))
                        .justify_between()
                        .child(label(drive.label.clone(), 13., INK).font_weight(FontWeight::MEDIUM))
                        .child(health(drive)),
                );
            let desc = [drive.model.as_str(), drive.kind.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            if !desc.is_empty() {
                item = item.child(hint(desc));
            }
            if drive.capacity > 0 {
                let used = drive.capacity.saturating_sub(drive.free);
                let ratio = used as f64 / drive.capacity as f64;
                item = item
                    .child(bar(
                        width,
                        5.,
                        ratio,
                        if ratio >= 0.95 { WARN } else { CURVE },
                    ))
                    .child(
                        row()
                            .justify_between()
                            .gap(px(8.))
                            .child(hint(format!("Занято {}", memory(used))))
                            .child(hint(format!("Свободно {}", memory(drive.free)))),
                    );
            }
            if let Some(io) = drive.rates {
                item = item.child(
                    row()
                        .gap(px(12.))
                        .child(label(format!("Чтение  {}", io_speed(io.read)), 12., ACCENT))
                        .child(label(
                            format!("Запись  {}", io_speed(io.write)),
                            12.,
                            0x087d69,
                        )),
                );
            }
            stats = stats.child(self.click(
                ("disk-summary", index),
                item,
                Cmd::Drive(Some(drive.id)),
                cx,
            ));
            if self.drive.is_some() || self.sample.drives.len() == 1 {
                if drive.capacity > 0 {
                    stats = stats.child(info_row("Объём томов", memory(drive.capacity)));
                }
                if drive.busy.is_some() {
                    stats = stats.child(info_row("Активное время", activity(drive)));
                }
                if let Some(iops) = drive.iops {
                    stats = stats.child(info_row("Операций в секунду", decimal(iops, 1)));
                }
                if drive.iops.is_some() || drive.latency_ms.is_some() {
                    stats = stats.child(info_row(
                        "Время отклика",
                        drive
                            .latency_ms
                            .map(|v| format!("{} мс", decimal(v, 2)))
                            .unwrap_or_else(|| "—".into()),
                    ));
                }
            } else {
                stats = stats.child(line());
            }
        }
        stats
    }

    pub(super) fn disk_ranking(&self, cx: &mut Context<Self>) -> Div {
        let width = (self.layout.content * 0.55 - 14.).round();
        let cell_width = if width < 440. { 96. } else { 114. };
        let mut panel = col().w(px(width)).flex_shrink_0().child(
            row()
                .h(px(42.))
                .justify_between()
                .child(heading(if width < 420. {
                    "Ввод-вывод"
                } else {
                    "Процессы · все диски"
                }))
                .child(self.click(
                    "all-disk-processes",
                    button("arrow-up-right", "Все процессы", Tone::Link),
                    Cmd::IoProcesses,
                    cx,
                )),
        );
        let mut header = row().h(px(32.)).px(px(8.)).rounded(px(6.)).bg(rgb(RAIL));
        for (i, (sort, caption)) in [
            (Sort::Disk, "Процесс"),
            (Sort::Read, "Чтение"),
            (Sort::Write, "Запись"),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.io_sort == sort;
            let item = row()
                .h_full()
                .gap(px(4.))
                .when(i == 0, |d| d.flex_1())
                .when(i != 0, |d| {
                    d.flex_shrink_0().w(px(cell_width)).justify_end()
                })
                .child(label(caption, 12., if active { ACCENT } else { SECOND }))
                .when(active, |d| d.child(icon("arrow-down", 13., ACCENT)));
            header = header.child(self.click(("sort-disk", i), item, Cmd::IoSort(sort), cx));
        }
        panel = panel.child(header);
        let mut processes = self
            .sample
            .processes
            .iter()
            .filter(|p| p.usage.disk.total() > 0. || Some(p.key) == self.comparison)
            .collect::<Vec<_>>();
        let key = |p: &Process| match self.io_sort {
            Sort::Read => p.usage.disk.read,
            Sort::Write => p.usage.disk.write,
            _ => p.usage.disk.total(),
        };
        processes.sort_unstable_by(|a, b| key(b).total_cmp(&key(a)).then(a.key.cmp(&b.key)));
        if processes.is_empty() {
            panel = panel.child(hint("Сейчас нет операций чтения или записи").my(px(14.)));
        }
        for process in processes.into_iter().take(7) {
            let active = self.comparison == Some(process.key);
            let mut item = row()
                .h(px(44.))
                .rounded(px(6.))
                .px(px(8.))
                .when(active, |d| d.bg(rgb(SELECT)))
                .when(!active, |d| d.hover(|d| d.bg(rgb(RAIL))))
                .child(self.process_icon(process, 19.))
                .child(
                    col()
                        .ml(px(9.))
                        .flex_1()
                        .child(
                            label(process.name.clone(), 13., if active { ACCENT } else { INK })
                                .w(px(width - cell_width * 2. - 44.))
                                .text_ellipsis(),
                        )
                        .child(hint(format!("PID {}", process.key.pid))),
                );
            for (value, color) in [
                (process.usage.disk.read, ACCENT),
                (process.usage.disk.write, 0x087d69),
            ] {
                item = item.child(row().w(px(cell_width)).flex_shrink_0().justify_end().child(
                    label(io_speed(value), 13., if value > 0. { color } else { MUTED }),
                ));
            }
            panel = panel.child(self.click(
                ("disk-pid", process.key.pid as usize),
                item,
                Cmd::Compare((!active).then_some(process.key)),
                cx,
            ));
        }
        panel.child(hint("По всем дискам и устройствам").mt(px(6.)))
    }
}
