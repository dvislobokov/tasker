use super::*;

fn ceiling(metric: Metric, total: u64, values: &[Reading]) -> f64 {
    match metric {
        Metric::Cpu | Metric::Gpu => 100.,
        Metric::Memory => gib(total).ceil().max(1.),
        Metric::Disk | Metric::Network => {
            let peak = values
                .iter()
                .map(|r| r.primary.max(r.secondary.unwrap_or_default()))
                .fold(0., f64::max);
            if peak <= 0. || (metric == Metric::Network && peak < 1.) {
                return 1.;
            }
            let unit = 10f64.powf(peak.log10().floor());
            (peak / unit).ceil() * unit
        }
    }
}

// A monotone Hermite curve joins measured points without inventing higher peaks.
fn interpolate(points: &[Point<Pixels>], mut emit: impl FnMut(Point<Pixels>)) {
    let slope = |i: usize| {
        let a = points[i];
        let b = points[i + 1];
        f32::from(b.y - a.y) / f32::from(b.x - a.x).max(0.001)
    };
    let tangent = |i: usize| {
        if i == 0 {
            return slope(0);
        }
        if i + 1 == points.len() {
            return slope(i - 1);
        }
        let (a, b) = (slope(i - 1), slope(i));
        if a * b <= 0. {
            0.
        } else {
            2. * a * b / (a + b)
        }
    };
    for (i, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let width = f32::from(b.x - a.x);
        let steps = ((width / 3.).ceil() as usize).clamp(1, 32);
        let left = tangent(i) * width;
        let right = tangent(i + 1) * width;
        for n in 1..steps {
            let t = n as f32 / steps as f32;
            let s = 1. - t;
            let y =
                a.y + (b.y - a.y) * (t * t * (3. - 2. * t)) + px(t * s * (s * left - t * right));
            emit(point(a.x + px(t * width), y));
        }
        emit(b);
    }
}

fn plot(window: &mut Window, bounds: Bounds<Pixels>, points: &[Point<Pixels>], color: Swatch) {
    if points.len() > 1 {
        let mut area = PathBuilder::fill();
        let mut line = PathBuilder::stroke(px(1.8));
        area.move_to(point(points[0].x, bounds.bottom()));
        area.line_to(points[0]);
        line.move_to(points[0]);
        interpolate(points, |pt| {
            area.line_to(pt);
            line.line_to(pt);
        });
        area.line_to(point(points.last().unwrap().x, bounds.bottom()));
        area.close();
        if let Ok(path) = area.build() {
            window.paint_path(
                path,
                linear_gradient(
                    180.,
                    linear_color_stop(color.alpha(0x38), 0.),
                    linear_color_stop(color.alpha(0x07), 1.),
                ),
            );
        }
        if let Ok(path) = line.build() {
            window.paint_path(path, color.rgb());
        }
    }
    if let Some(p) = points.last() {
        window.paint_quad(quad(
            Bounds::new(point(p.x - px(4.), p.y - px(4.)), size(px(8.), px(8.))),
            px(4.),
            color.rgb(),
            px(2.),
            SURFACE.rgb(),
            BorderStyle::Solid,
        ));
    }
}

fn metric_value(metric: Metric, value: f64) -> String {
    match metric {
        Metric::Cpu | Metric::Gpu => speed(value, "%"),
        Metric::Memory => memory((value * 1_073_741_824.) as u64),
        _ => speed(value, metric.unit()),
    }
}

impl Tasker {
    fn active_gpu(&self) -> Option<&Gpu> {
        self.sample.gpus.iter().find(|g| Some(g.id) == self.gpu)
    }

    fn process_value(&self, process: &Process) -> Option<f64> {
        if self.metric == Metric::Gpu {
            self.active_gpu()?
                .process_busy(process.key.pid)
                .map(f64::from)
        } else {
            process.usage.value(self.metric)
        }
    }

    fn gpu_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut tabs = row().w_full().flex_wrap().mt(px(12.)).gap(px(6.));
        for (index, gpu) in self.sample.gpus.iter().enumerate() {
            let active = Some(gpu.id) == self.gpu;
            let color = if active { ACCENT } else { SECOND };
            let load = gpu
                .busy
                .map(|v| speed(v as f64, "%"))
                .unwrap_or_else(|| "—".into());
            let item = row()
                .h(px(32.))
                .gap(px(9.))
                .px(px(10.))
                .rounded(px(7.))
                .when(active, |d| d.bg(SELECT.rgb()))
                .when(!active, |d| d.hover(|d| d.bg(RAIL.rgb())))
                .child(label(format!("GPU {index}"), 12., color).font_weight(FontWeight::MEDIUM))
                .child(label(gpu.name.clone(), 12., color))
                .child(label(load, 12., color).font_weight(FontWeight::MEDIUM));
            tabs = tabs.child(self.click(("gpu", index), item, Cmd::Gpu(gpu.id), cx));
        }
        tabs
    }

    fn graph(&self, data: Vec<Reading>, cx: &mut Context<Self>) -> Div {
        let disk = self.metric == Metric::Disk;
        let axis = if disk { 84. } else { 54. };
        let width = (self.layout.content - axis - 46.).max(400.);
        let tabs = (disk && !self.sample.drives.is_empty())
            || (self.metric == Metric::Gpu && self.sample.gpus.len() > 1);
        let height = (self.layout.height * 0.27 - if tabs { 44. } else { 0. }).clamp(140., 276.);
        let period = self.period;
        let y_max = ceiling(self.metric, self.sample.host.total_memory, &data);
        let (divisor, unit) = io_unit(y_max * 1_048_576.);
        let scale = if disk { 1_048_576. / divisor } else { 1. };
        let mut graph = div()
            .relative()
            .h(px(height + 34.))
            .w_full()
            .flex_shrink_0()
            .mt(px(6.));
        for n in 0..=4 {
            let at = n as f32 / 4.;
            let value = y_max * scale * (1. - at as f64);
            let mut text = decimal(value, if value.fract() < 0.001 { 0 } else { 1 });
            if matches!(self.metric, Metric::Cpu | Metric::Gpu) {
                text.push('%');
            } else if disk && n == 0 {
                text.push(' ');
                text.push_str(unit);
            }
            graph = graph.child(
                label(text, 11., MUTED)
                    .absolute()
                    .top(px(height * at - 4.))
                    .left_0()
                    .w(px(axis - 12.))
                    .text_right(),
            );
        }
        let ticks = if self.period == 60 { 6 } else { 5 };
        for n in 0..=ticks {
            let ratio = n as f32 / ticks as f32;
            let seconds = (period as f32 * (1. - ratio)).round() as u64;
            let label_text = if n == ticks {
                tr::now().to_owned()
            } else if period == 60 {
                tr::seconds_ago(seconds)
            } else {
                tr::minutes_ago(seconds / 60)
            };
            let offset = if n == ticks {
                60.
            } else if n == 0 {
                0.
            } else {
                30.
            };
            graph = graph.child(
                label(label_text, 11., MUTED)
                    .absolute()
                    .top(px(height + 12.))
                    .left(px(axis + width * ratio - offset))
                    .w(px(60.))
                    .when(n == ticks, |d| d.text_right())
                    .when(n > 0 && n < ticks, |d| d.text_center()),
            );
        }
        let cursor = self.graph_cursor;
        let hovered = cursor.and_then(|mouse| {
            let ago = period as f64 * (1. - mouse as f64);
            data.iter()
                .min_by(|a, b| (a.ago - ago).abs().total_cmp(&(b.ago - ago).abs()))
                .copied()
                .filter(|v| (v.ago - ago).abs() <= self.prefs.interval as f64 * 1.5)
        });
        let left = self.layout.rail + self.layout.pad + axis + 21.;
        let compare = disk || self.comparison.is_some();
        let plot_area = div()
            .absolute()
            .left(px(axis))
            .top(px(6.))
            .w(px(width))
            .h(px(height))
            .id("chart")
            .cursor_crosshair()
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                this.graph_cursor = Some(((f32::from(ev.position.x) - left) / width).clamp(0., 1.));
                cx.notify();
            }))
            .on_hover(cx.listener(|this, is_over: &bool, _, cx| {
                if !*is_over {
                    this.graph_cursor = None;
                    cx.notify();
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let mut grid = PathBuilder::stroke(px(1.)).dash_array(&[px(3.), px(4.)]);
                        for i in 0..=4 {
                            let y = bounds.top() + bounds.size.height * (i as f32 * 0.25);
                            grid.move_to(point(bounds.left(), y));
                            grid.line_to(point(bounds.right(), y));
                        }
                        if let Ok(path) = grid.build() {
                            window.paint_path(path, GRID.rgb());
                        }
                        let at = |ago: f64, v: f64| {
                            point(
                                bounds.right() - bounds.size.width * (ago as f32 / period as f32),
                                bounds.bottom()
                                    - bounds.size.height * (v / y_max).clamp(0., 1.) as f32,
                            )
                        };
                        for compare_line in [false, true] {
                            if compare_line && !compare {
                                break;
                            }
                            let color = if disk {
                                if compare_line { WRITE_CURVE } else { CURVE }
                            } else if !compare_line && compare {
                                COMPARE_CURVE
                            } else {
                                CURVE
                            };
                            let mut points = Vec::new();
                            let mut last = None;
                            for p in &data {
                                let value = if compare_line {
                                    p.secondary
                                } else {
                                    Some(p.primary)
                                };
                                if value.is_none() || last.is_some_and(|t: f64| t - p.ago > 7.5) {
                                    plot(window, bounds, &points, color);
                                    points.clear();
                                }
                                if let Some(v) = value {
                                    points.push(at(p.ago, v));
                                }
                                last = Some(p.ago);
                            }
                            plot(window, bounds, &points, color);
                        }
                        if let Some(v) = hovered {
                            let p = at(v.ago, v.primary);
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(p.x, bounds.top()),
                                    size(px(1.), bounds.size.height),
                                ),
                                CROSSHAIR.rgb(),
                            ));
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(p.x - px(3.), p.y - px(3.)),
                                    size(px(6.), px(6.)),
                                ),
                                ACCENT.rgb(),
                            ));
                            if disk && let Some(value) = v.secondary {
                                let w = at(v.ago, value);
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(w.x - px(3.), w.y - px(3.)),
                                        size(px(6.), px(6.)),
                                    ),
                                    WRITE_CURVE.rgb(),
                                ));
                            }
                        }
                    },
                )
                .size_full(),
            );
        graph = graph.child(plot_area);
        if let Some(reading) = hovered {
            let text = if disk {
                tr::disk_tooltip(
                    reading.ago.round(),
                    io_speed(reading.primary * 1_048_576.),
                    io_speed(reading.secondary.unwrap_or_default() * 1_048_576.),
                )
            } else {
                tr::point_tooltip(
                    reading.ago.round(),
                    metric_value(self.metric, reading.primary),
                )
            };
            graph = graph.child(
                label(text, 12., ON_SOLID)
                    .absolute()
                    .bg(TOOLTIP.rgb())
                    .rounded(px(6.))
                    .px(px(9.))
                    .py(px(4.))
                    .top(px(12.))
                    .left(px((width * cursor.unwrap_or_default() + axis + 10.)
                        .min(width + axis - if disk { 352. } else { 150. }))),
            );
        }
        graph
    }

    fn metrics(&self, cx: &mut Context<Self>) -> Div {
        let tight = self.layout.content < 1000.;
        let mut top = row()
            .w_full()
            .gap(px(if tight { 6. } else { 14. }))
            .h(px(52.))
            .flex_shrink_0();
        for (i, metric) in Metric::ALL.iter().enumerate() {
            let color = if *metric == self.metric {
                ACCENT
            } else {
                SECOND
            };
            let percent = matches!(metric, Metric::Cpu | Metric::Gpu);
            let reading = if *metric == Metric::Gpu {
                self.active_gpu().and_then(|gpu| gpu.busy).map(f64::from)
            } else if *metric == Metric::Disk && self.metric == Metric::Disk {
                self.disk_rates().map(|io| io.total() / 1_048_576.)
            } else {
                self.sample.usage.value(*metric)
            };
            let mut text = reading.map(|v| decimal(v, 1)).unwrap_or_else(|| "—".into());
            let unit = if *metric == Metric::Disk
                && let Some(rate) = reading
            {
                let (value, label) = io_reading(rate * 1_048_576.);
                text = value;
                label.to_owned()
            } else if reading.is_none() {
                String::new()
            } else if *metric == Metric::Memory && !tight {
                tr::memory_capacity(gib(self.sample.host.total_memory).round())
            } else {
                metric.unit().to_owned()
            };
            let mut item = col()
                .justify_center()
                .flex_1()
                .h_full()
                .gap(px(4.))
                .rounded(px(6.))
                .hover(|d| d.bg(RAIL.rgb()))
                .child(
                    row()
                        .gap(px(7.))
                        .when(*metric == self.metric, |d| {
                            d.child(dot(CURVE).rounded(px(2.)).size(px(8.)))
                        })
                        .child(label(
                            if self.layout.content < 820. && *metric == Metric::Cpu {
                                tr::cpu()
                            } else {
                                metric.label()
                            },
                            13.,
                            color,
                        )),
                );
            let value = row()
                .gap(px(5.))
                .items_baseline()
                .child(
                    label(
                        text,
                        if tight { 18. } else { 22. },
                        if *metric == self.metric { ACCENT } else { INK },
                    )
                    .line_height(px(26.))
                    .font_weight(FontWeight::MEDIUM),
                )
                .child(label(
                    unit,
                    if percent {
                        if tight { 15. } else { 19. }
                    } else {
                        12.
                    },
                    if percent { color } else { MUTED },
                ));
            item = item.child(value);
            top = top.child(self.click(("metric", i), item, Cmd::Metric(*metric), cx));
            if i + 1 < Metric::ALL.len() {
                top = top.child(vline(42.));
            }
        }
        let mut periods = row()
            .rounded(px(8.))
            .p(px(3.))
            .gap(px(1.))
            .bg(PERIOD_TRACK.rgb())
            .flex_shrink_0();
        for v in [1, 5, 15] {
            let active = self.period == v * 60;
            let item = row()
                .h(px(26.))
                .rounded(px(6.))
                .px(px(if tight { 6. } else { 10. }))
                .when(active, |d| {
                    d.bg(PANEL.rgb())
                        .shadow_sm()
                        .font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |d| d.hover(|h| h.bg(PERIOD_HOVER.rgb())))
                .child(label(
                    if tight { v.to_string() } else { tr::minutes(v) },
                    12.,
                    if active { INK } else { SECOND },
                ));
            periods =
                periods.child(self.click(("period", v as usize), item, Cmd::Period(v * 60), cx));
        }
        top.child(periods).child(
            self.click(
                "chart-collapse",
                button(
                    if self.graph_open {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    },
                    "",
                    Tone::Plain,
                )
                .size(px(24.)),
                Cmd::Graph,
                cx,
            ),
        )
    }

    fn stats(&self, data: &[Reading], cx: &mut Context<Self>) -> Div {
        let sample = &self.sample;
        let h = &sample.host;
        let mut stats = col().flex_1().child(
            row()
                .justify_between()
                .h(px(42.))
                .child(heading(if self.metric == Metric::Gpu {
                    tr::graphics_card()
                } else {
                    self.metric.label()
                }))
                .child(hint(tr::period_label(self.period / 60))),
        );
        let rows: Vec<(&str, String)> = match self.metric {
            Metric::Cpu => vec![
                (tr::processor(), h.cpu_name.clone()),
                (tr::logical_cores(), h.cores.to_string()),
                (tr::processes(), sample.processes.len().to_string()),
                (tr::threads(), {
                    let n = sample
                        .processes
                        .iter()
                        .filter_map(|p| p.threads)
                        .sum::<usize>();
                    if n > 0 {
                        n.to_string()
                    } else {
                        "—".to_string()
                    }
                }),
            ],
            Metric::Memory => vec![
                (tr::installed(), memory(h.total_memory)),
                (tr::in_use(), memory(sample.usage.memory)),
                (
                    tr::available(),
                    memory(h.total_memory.saturating_sub(sample.usage.memory)),
                ),
                (tr::swap(), memory(h.swap)),
            ],
            Metric::Disk => return self.disk_stats(cx),
            Metric::Network => {
                let (rx, tx) = sample.traffic();
                vec![
                    (tr::receive(), speed(mbps(rx), tr::megabits_per_sec())),
                    (tr::send(), speed(mbps(tx), tr::megabits_per_sec())),
                    (tr::interfaces(), sample.interfaces.len().to_string()),
                    (tr::connections(), sample.sockets.len().to_string()),
                ]
            }
            Metric::Gpu => {
                let Some(gpu) = self.active_gpu() else {
                    return stats;
                };
                let mut fields = Vec::new();
                if let Some(used) = gpu.dedicated {
                    let mut amount = memory(used);
                    if let Some(total) = gpu.capacity {
                        amount.push_str(&tr::of_capacity(memory(total)));
                    }
                    fields.push((tr::video_memory(), amount));
                } else if let Some(capacity) = gpu.capacity {
                    fields.push((tr::vram_capacity(), memory(capacity)));
                }
                if let Some(shared) = gpu.shared {
                    fields.push((tr::shared_memory(), memory(shared)));
                }
                fields
            }
        };
        for (label, value) in rows {
            stats = stats
                .child(info_row(label, value).when(self.metric == Metric::Gpu, |d| d.h(px(35.))));
        }
        if self.metric == Metric::Gpu
            && let Some(gpu) = self.active_gpu()
        {
            let mut types: Vec<(&str, f32)> = Vec::new();
            for (name, value) in &gpu.engines {
                if let Some((_, peak)) = types.iter_mut().find(|(kind, _)| *kind == name.as_str()) {
                    *peak = peak.max(*value);
                } else {
                    types.push((name.as_str(), *value));
                }
            }
            for (name, value) in types {
                if value > 0.
                    || [
                        "3D",
                        tr::copy_engine(),
                        tr::video_encode(),
                        tr::video_decode(),
                    ]
                    .contains(&name)
                {
                    stats =
                        stats.child(info_row(name.to_owned(), speed(value as f64, "%")).h(px(35.)));
                }
            }
        }
        if data.is_empty() {
            return stats;
        }
        let avg = data.iter().map(|r| r.primary).sum::<f64>() / data.len() as f64;
        let peak = data.iter().map(|r| r.primary).fold(0., f64::max);
        stats
            .child(info_row(tr::average(), metric_value(self.metric, avg)))
            .child(info_row(tr::maximum(), metric_value(self.metric, peak)))
    }
    fn ranking(&self, cx: &mut Context<Self>) -> Div {
        if self.metric == Metric::Disk {
            return self.disk_ranking(cx);
        }
        let network = self.metric == Metric::Network;
        let show_interfaces = network && self.sample.transfers.is_empty();
        let width = (self.layout.content * 0.55 - 14.).round();
        let mut panel = col().w(px(width)).flex_shrink_0().gap(px(4.)).child(
            row()
                .h(px(42.))
                .justify_between()
                .child(heading(if show_interfaces {
                    tr::interfaces()
                } else {
                    tr::process_load()
                }))
                .child(self.click(
                    "rank-all",
                    button(
                        "arrow-up-right",
                        if network {
                            tr::connections()
                        } else {
                            tr::all_processes()
                        },
                        Tone::Link,
                    ),
                    Cmd::Go(if network {
                        Page::Network
                    } else {
                        Page::Processes
                    }),
                    cx,
                )),
        );
        if show_interfaces {
            if let Some(note) = self.sample.transfer_warning {
                panel = panel.child(div().text_size(px(12.)).text_color(MUTED.rgb()).child(note));
            }
            for n in &self.sample.interfaces {
                panel = panel.child(
                    row()
                        .h(px(48.))
                        .gap(px(12.))
                        .child(icon("network", 18., SECOND))
                        .child(
                            col()
                                .flex_1()
                                .child(label(n.name.clone(), 13., INK).w_full())
                                .child(hint(n.address.clone()).w_full()),
                        )
                        .child(label(
                            speed(mbps(n.received + n.sent), tr::megabits_per_sec()),
                            13.,
                            INK,
                        )),
                );
            }
        } else {
            let mut top = self
                .sample
                .processes
                .iter()
                .filter_map(|p| self.process_value(p).map(|v| (p, v)))
                .filter(|(p, v)| {
                    self.metric != Metric::Gpu || *v > 0. || self.comparison == Some(p.key)
                })
                .collect::<Vec<_>>();
            if self.metric == Metric::Gpu && top.is_empty() {
                let message = if self
                    .active_gpu()
                    .is_some_and(|gpu| !gpu.processes.is_empty())
                {
                    tr::gpu_idle()
                } else {
                    tr::no_process_gpu()
                };
                panel = panel.child(hint(message).mt(px(12.)));
            }
            top.sort_by(|a, b| b.1.total_cmp(&a.1));
            let max = top.first().map_or(1., |v| v.1.max(f64::EPSILON));
            for (p, value) in top.into_iter().take(6) {
                let active = self.comparison == Some(p.key);
                let color = if active { ACCENT } else { INK };
                let item = row()
                    .gap(px(12.))
                    .px(px(8.))
                    .h(px(40.))
                    .rounded(px(7.))
                    .when(active, |d| d.bg(SELECT.rgb()))
                    .when(!active, |d| d.hover(|d| d.bg(RAIL.rgb())))
                    .child(self.process_icon(p, 20.))
                    .child(
                        col()
                            .flex_1()
                            .child(
                                label(p.name.clone(), 13., color)
                                    .w(px((width * 0.71 - 158.).max(60.)))
                                    .text_ellipsis(),
                            )
                            .when(self.metric == Metric::Gpu || network, |d| {
                                d.child(hint(format!("PID {}", p.key.pid)))
                            }),
                    )
                    .child(bar(
                        width * 0.29,
                        6.,
                        value / max,
                        if active { CURVE } else { BAR_INACTIVE },
                    ))
                    .child(row().w(px(86.)).flex_shrink_0().justify_end().child(label(
                        metric_value(self.metric, value),
                        13.,
                        color,
                    )));
                panel = panel.child(self.click(
                    ("rank", p.key.pid as usize),
                    item,
                    Cmd::Compare((!active).then_some(p.key)),
                    cx,
                ));
            }
        }
        panel
    }
    pub(super) fn performance(&self, cx: &mut Context<Self>) -> Div {
        let is_gpu = self.metric == Metric::Gpu;
        let disk = self.metric == Metric::Disk;
        let data = if disk {
            self.history
                .disk_readings(self.drive, self.period, self.comparison)
        } else if is_gpu {
            self.gpu
                .map(|id| self.history.gpu_readings(id, self.period, self.comparison))
                .unwrap_or_default()
        } else {
            self.history
                .readings(self.metric, self.period, self.comparison)
        };
        let stats = self.stats(&data, cx);
        let mut chart = col()
            .flex_shrink_0()
            .w_full()
            .px(px(20.))
            .py(px(16.))
            .border_1()
            .border_color(LINE.rgb())
            .rounded(px(14.))
            .child(self.metrics(cx));
        if is_gpu && self.sample.gpus.len() > 1 {
            chart = chart.child(self.gpu_tabs(cx));
        }
        if disk && !self.sample.drives.is_empty() {
            chart = chart.child(self.drive_tabs(cx));
        }
        if disk && self.graph_open {
            if self.drive.is_some() && self.disk_rates().is_none() {
                chart = chart.child(
                    col()
                        .h(px(154.))
                        .justify_center()
                        .items_center()
                        .child(hint(tr::disk_stats_missing())),
                );
            } else {
                let legend = self.disk_legend(data.len() < 2, cx);
                chart = chart.child(self.graph(data, cx)).child(legend);
            }
        } else if is_gpu
            && self.graph_open
            && self.active_gpu().is_none_or(|gpu| gpu.busy.is_none())
        {
            let reason = if !self.ready || !self.sample.measured {
                tr::collecting()
            } else if self.active_gpu().is_some() {
                tr::gpu_driver_unavailable()
            } else {
                tr::no_gpu()
            };
            chart = chart.child(
                col()
                    .h(px(154.))
                    .justify_center()
                    .items_center()
                    .gap(px(8.))
                    .child(icon("monitor", 24., MUTED))
                    .when_some(self.active_gpu(), |d, gpu| {
                        d.child(heading(gpu.name.clone()))
                    })
                    .child(hint(reason)),
            );
        } else if self.graph_open {
            let mut legend =
                row()
                    .mt(px(10.))
                    .gap(px(8.))
                    .child(
                        div().w(px(16.)).h(px(3.)).rounded_full().bg(
                            (if self.comparison.is_some() {
                                COMPARE_CURVE
                            } else {
                                CURVE
                            })
                            .rgb(),
                        ),
                    )
                    .child(hint(if is_gpu {
                        self.active_gpu()
                            .map(|g| g.name.clone())
                            .unwrap_or_default()
                    } else {
                        tr::whole_system().to_owned()
                    }));
            if let Some(key) = self.comparison {
                let desc = self
                    .sample
                    .process(key)
                    .map(|p| {
                        format!(
                            "{}  {}",
                            p.name,
                            self.process_value(p)
                                .map(|v| metric_value(self.metric, v))
                                .unwrap_or_else(|| "—".into())
                        )
                    })
                    .unwrap_or_else(|| tr::pid_ended(key.pid));
                legend = legend
                    .child(div().w(px(16.)).h(px(3.)).ml(px(10.)).bg(CURVE.rgb()))
                    .child(label(desc, 12., SECOND))
                    .child(self.click(
                        "remove-chart",
                        row().child(icon("x", 14., SECOND)),
                        Cmd::Compare(None),
                        cx,
                    ));
            }
            if data.len() < 2 {
                legend = legend.child(spacer()).child(hint(tr::collecting()));
            }
            chart = chart.child(self.graph(data, cx)).child(legend);
        }
        col().flex_1().overflow_hidden().child(
            div()
                .id("performance-scroll")
                .flex_1()
                .overflow_y_scroll()
                .child(
                    col().gap(px(16.)).pb(px(20.)).child(chart).child(
                        row()
                            .items_start()
                            .gap(px(20.))
                            .child(self.ranking(cx))
                            .child(stats),
                    ),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Metric, Reading, ceiling};
    #[test]
    fn graph_scale_includes_peaks_and_empty_history() {
        assert_eq!(ceiling(Metric::Cpu, 0, &[]), 100.);
        assert_eq!(ceiling(Metric::Gpu, 0, &[]), 100.);
        assert_eq!(ceiling(Metric::Memory, 32 << 30, &[]), 32.);
        assert_eq!(ceiling(Metric::Network, 0, &[]), 1.);
        let small = [Reading {
            ago: 0.,
            primary: 0.005,
            secondary: Some(0.08),
        }];
        assert!(ceiling(Metric::Disk, 0, &small) < 1.);
        assert_eq!(ceiling(Metric::Network, 0, &small), 1.);
        assert_eq!(
            ceiling(
                Metric::Disk,
                0,
                &[Reading {
                    ago: 0.,
                    primary: 4.,
                    secondary: Some(103.)
                }]
            ),
            200.
        );
    }
    #[test]
    fn curve_stays_between_adjacent_measurements() {
        let samples = [(0., 2.), (25., 73.), (30., 74.), (80., 14.), (98., 51.)]
            .map(|(x, y)| gpui::point(gpui::px(x), gpui::px(y)));
        let mut interval = 0;
        super::interpolate(&samples, |p| {
            let (a, b) = (samples[interval], samples[interval + 1]);
            assert!(p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y));
            if p == b {
                interval += 1;
            }
        });
        assert_eq!(interval, samples.len() - 1);
    }
}
