use super::*;
type MenuEntry<'a> = (&'a str, &'static str, Option<bool>, Cmd);
impl Tasker {
    pub(super) fn menu_entries(&self, popup: Popup) -> (&str, Vec<MenuEntry<'_>>) {
        let mut entries: Vec<MenuEntry<'_>> = Vec::new();
        let mut title = "";
        match popup {
            Popup::ProcessView => {
                title = "Отображение процессов";
                let active = self.prefs.process_view;
                for (text, view) in [
                    ("По приложениям", ProcessView::Applications),
                    ("Дерево по PID", ProcessView::Tree),
                    ("Плоский список", ProcessView::Flat),
                ] {
                    entries.push((text, "", Some(active == view), Cmd::View(view)));
                }
                if active != ProcessView::Flat {
                    entries.push((
                        "Развернуть всё",
                        "chevron-down",
                        None,
                        Cmd::ExpandBranches(true),
                    ));
                    entries.push((
                        "Свернуть всё",
                        "chevron-up",
                        None,
                        Cmd::ExpandBranches(false),
                    ));
                }
            }
            Popup::Filters => {
                title = "Владелец и состояние";
                entries.push((
                    self.owner_filter.as_deref().unwrap_or("Все пользователи"),
                    "chevrons-up-down",
                    None,
                    Cmd::Menu(Popup::Owners),
                ));
                for (text, state) in [
                    ("Все состояния", None),
                    ("Выполняются", Some(false)),
                    ("Приостановлены", Some(true)),
                ] {
                    entries.push((
                        text,
                        "",
                        Some(self.state_filter == state),
                        Cmd::ByState(state),
                    ));
                }
                for (i, name) in ["ЦП от 1 %", "Память от 100 МБ", "С сетевыми соединениями"]
                    .iter()
                    .enumerate()
                {
                    entries.push((name, "", Some(self.filters[i]), Cmd::Filter(i)));
                }
                entries.push(("Сбросить фильтры", "rotate-ccw", None, Cmd::ResetFilters));
            }
            Popup::Owners => {
                title = "Владелец";
                entries.push((
                    "Все пользователи",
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
                            "Неизвестный владелец"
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
                title = "Вид таблицы";
                entries.push((
                    "Плоский список",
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
                entries.push(("Показать все", "columns-3", None, Cmd::ResetColumns));
            }
            Popup::Interval => {
                title = "Интервал обновления";
                for (i, text) in [(1, "1 секунда"), (2, "2 секунды"), (5, "5 секунд")]
                {
                    entries.push((text, "", Some(self.prefs.interval == i), Cmd::Interval(i)));
                }
                entries.push((
                    if self.paused {
                        "Продолжить"
                    } else {
                        "Приостановить"
                    },
                    if self.paused { "play" } else { "pause" },
                    None,
                    Cmd::Pause,
                ));
            }
            Popup::Level => {
                for (name, level) in [
                    ("Все уровни", None),
                    ("Ошибки", Some(Level::Error)),
                    ("Предупреждения", Some(Level::Warn)),
                    ("Сведения", Some(Level::Info)),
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
                        "Развернуть группу",
                        "chevron-down",
                        None,
                        Cmd::ToggleBranch(key),
                    ));
                    if self.prefs.process_view == ProcessView::Applications {
                        let pinned = self.prefs.pins.contains(&p.pin_id());
                        entries.push((
                            if pinned {
                                "Открепить"
                            } else {
                                "Закрепить"
                            },
                            if pinned { "pin-off" } else { "pin" },
                            None,
                            Cmd::Pin(key),
                        ));
                    }
                    return (title, entries);
                }
                entries.push(("Сведения", "info", None, Cmd::Modal(Modal::Process(key))));
                entries.push((
                    "Производительность",
                    "activity",
                    None,
                    Cmd::Compare(Some(key)),
                ));
                entries.push(("Сетевые соединения", "network", None, Cmd::Sockets(key)));
                let pinned = self.prefs.pins.contains(&p.pin_id());
                entries.push((
                    if pinned {
                        "Открепить"
                    } else {
                        "Закрепить"
                    },
                    if pinned { "pin-off" } else { "pin" },
                    None,
                    Cmd::Pin(key),
                ));
                entries.push((
                    "Копировать PID",
                    "copy",
                    None,
                    Cmd::Copy(key.pid.to_string()),
                ));
                if !p.protected {
                    let action = if p.paused {
                        ProcessAction::Resume
                    } else {
                        ProcessAction::Suspend
                    };
                    entries.push((
                        if p.paused {
                            "Возобновить"
                        } else {
                            "Приостановить"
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
                        "Завершить",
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
            .bg(rgb(WHITE))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(EDGE))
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
                .when(self.menu_selection == Some(i), |d| d.bg(rgb(SELECT)))
                .rounded(px(6.))
                .gap(px(10.))
                .px(px(10.))
                .hover(|d| d.bg(rgb(HOVER)));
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
        .text_color(rgb(SECOND))
        .line_height(px(20.))
        .child(text.into())
}

fn confirmation(action: &Confirm) -> (&'static str, String, &'static str, bool) {
    match action {
        Confirm::Process(key, name, ProcessAction::Terminate) => (
            "Завершить процесс?",
            format!(
                "{name} · PID {}\nНесохранённые данные могут быть потеряны.",
                key.pid
            ),
            "Завершить",
            true,
        ),
        Confirm::Process(key, name, ProcessAction::Suspend) => (
            "Приостановить процесс?",
            format!(
                "{name} · PID {}\nПриложение перестанет отвечать до возобновления работы.",
                key.pid
            ),
            "Приостановить",
            false,
        ),
        Confirm::Process(key, name, ProcessAction::Resume) => (
            "Возобновить процесс?",
            format!("{name} · PID {}", key.pid),
            "Возобновить",
            false,
        ),
        Confirm::Service(s, action) => {
            let (title, button, danger) = match action {
                ServiceAction::Start => ("Запустить службу?", "Запустить", false),
                ServiceAction::Stop => ("Остановить службу?", "Остановить", true),
                ServiceAction::Restart => ("Перезапустить службу?", "Перезапустить", true),
                ServiceAction::Automatic(true) => {
                    ("Включить автозапуск службы?", "Включить", false)
                }
                ServiceAction::Automatic(false) => {
                    ("Отключить автозапуск службы?", "Отключить", true)
                }
            };
            let warning = if danger {
                "\nЭто может повлиять на работу зависимых приложений."
            } else {
                ""
            };
            (
                title,
                format!("{} · {}{warning}", s.title, s.name),
                button,
                danger,
            )
        }
        Confirm::Startup(item) => {
            let (title, button) = if item.enabled {
                ("Отключить автозагрузку?", "Отключить")
            } else {
                ("Включить автозагрузку?", "Включить")
            };
            (
                title,
                format!(
                    "{}\nИзменение вступит в силу при следующем входе в систему.",
                    item.name
                ),
                button,
                item.enabled,
            )
        }
    }
}

impl Tasker {
    fn actions(&self, title: &'static str, cmd: Cmd, danger: bool, cx: &mut Context<Self>) -> Div {
        row()
            .justify_end()
            .gap(px(8.))
            .mt(px(18.))
            .child(self.click("cancel", button("", "Отмена", Tone::Normal), Cmd::Close, cx))
            .child(self.click(
                "ok",
                button("", title, if danger { Tone::Delete } else { Tone::Primary }),
                cmd,
                cx,
            ))
    }
    fn settings(&self, cx: &mut Context<Self>) -> Div {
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
                        .bg(rgb(if active { SELECT } else { RAIL }))
                        .hover(|d| d.bg(rgb(0xe4edff)))
                        .child(label(
                            format!("{v} с"),
                            13.,
                            if active { ACCENT } else { SECOND },
                        )),
                    Cmd::Interval(v),
                    cx,
                ),
            );
        }
        let mut panel = col().child(
            row()
                .justify_between()
                .h(px(52.))
                .child(label("Интервал обновления", 14., INK))
                .child(interval),
        );
        for (i, (text, on, cmd)) in [
            ("Компактные строки", self.prefs.compact, Cmd::Compact),
            ("Полосы загрузки ЦП", self.prefs.bars, Cmd::Bars),
            (
                "Свёрнутая боковая панель",
                self.prefs.collapsed,
                Cmd::Collapse,
            ),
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
                        .border_color(rgb(LINE))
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
                .child(self.click("done", button("", "Готово", Tone::Primary), Cmd::Close, cx)),
        )
    }
    fn picker_search(&self) -> Div {
        row()
            .h(px(36.))
            .gap(px(8.))
            .px(px(10.))
            .border_1()
            .border_color(rgb(EDGE))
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
                    .hover(|d| d.bg(rgb(RAIL)))
                    .child(icon("scroll-text", 18., ACCENT))
                    .child(label("Все службы", 14., ACCENT)),
                Cmd::Journal(None),
                cx,
            ),
        );
        if self.services_busy && self.services.is_empty() {
            return body.child(hint("Чтение служб…"));
        }
        if let Some(err) = &self.services_error {
            return body.child(paragraph(err.clone()));
        }
        if rows.is_empty() {
            return body.child(hint("Службы не найдены"));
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
                .child(hint("Приложения не найдены"));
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
            return empty("info", "Процесс завершён", format!("PID {}", key.pid));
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
                            if pinned {
                                "Открепить"
                            } else {
                                "Закрепить"
                            },
                            Tone::Normal,
                        ),
                        Cmd::Pin(key),
                        cx,
                    )),
            )
            .child(info_row("PID", format!("{}", key.pid)))
            .child(info_row("Пользователь", p.owner.clone()))
            .child(info_row("Время работы", duration(p.runtime)))
            .child(info_row(
                "ЦП и память",
                format!(
                    "{} %  ·  {}",
                    decimal(p.usage.cpu as f64, 1),
                    memory(p.usage.memory)
                ),
            ));
        if self.sample.measured {
            body = body
                .child(info_row("Чтение", io_speed(p.usage.disk.read)))
                .child(info_row("Запись", io_speed(p.usage.disk.write)));
        }
        for gpu in &self.sample.gpus {
            if let Some(busy) = gpu.process_busy(p.key.pid) {
                body = body.child(info_row(gpu.name.clone(), speed(busy as f64, "%")));
            }
        }
        if let Some(threads) = p.threads {
            body = body.child(info_row("Потоки", threads.to_string()));
        }
        if let Some(parent) = p.parent {
            let name = self
                .sample
                .by_pid(parent)
                .map(|p| format!("{} · PID {parent}", p.name))
                .unwrap_or_else(|| format!("PID {parent}"));
            body = body.child(info_row("Родительский процесс", name));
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
                    button("activity", "Производительность", Tone::Normal),
                    Cmd::Compare(Some(key)),
                    cx,
                ))
                .child(self.click(
                    "to-sockets",
                    button("network", "Соединения", Tone::Normal),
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
            Modal::Settings => ("Настройки", self.settings(cx)),
            Modal::Sources => ("Источник событий", self.sources(cx)),
            Modal::Pins => ("Закрепить процесс", self.pin_chooser(cx)),
            Modal::Process(key) => ("Сведения о процессе", self.process_detail(key, cx)),
            Modal::Service(service) => (
                "Сведения о службе",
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
                    .border_color(rgb(if focused { CURVE } else { EDGE }))
                    .rounded(px(8.))
                    .child(div().flex_1().h(px(20.)).child(self.program.clone()));
                (
                    "Запустить программу",
                    col()
                        .gap(px(10.))
                        .child(row().gap(px(8.)).child(field).child(self.click(
                            "browse",
                            button("folder-open", "Обзор", Tone::Normal),
                            Cmd::Choose,
                            cx,
                        )))
                        .child(hint("Укажите один исполняемый файл без аргументов."))
                        .child(self.actions("Запустить", Cmd::Launch, false, cx)),
                )
            }
            Modal::Shortcuts => {
                let mut body = col();
                let mac = cfg!(target_os = "macos");
                for (title, binding) in [
                    (
                        "Перейти к разделу",
                        if mac { "⌥ 1 – 6" } else { "Alt 1 – 6" },
                    ),
                    ("Поиск", if mac { "⌘ K" } else { "Ctrl K" }),
                    ("Приостановить обновление", "Пробел"),
                    ("Обновить сейчас", "F5"),
                    ("Выбор строки", "↑   ↓"),
                    ("Свернуть или раскрыть ветку", "←   →"),
                    ("Сведения о процессе", "Enter"),
                    ("Меню процесса", "Shift F10"),
                    ("Завершить с подтверждением", "Delete"),
                    (
                        "Запустить программу",
                        if mac { "⌘ Enter" } else { "Ctrl Enter" },
                    ),
                    ("Настройки", if mac { "⌘ ," } else { "Ctrl ," }),
                    ("Закрыть или снять выделение", "Esc"),
                ] {
                    body = body.child(
                        row()
                            .justify_between()
                            .h(px(36.))
                            .child(label(title, 13., INK))
                            .child(keys(binding)),
                    );
                }
                ("Сочетания клавиш", body)
            }
            Modal::Device => {
                let h = &self.sample.host;
                let mut body = col()
                    .child(info_row("Имя компьютера", h.name.clone()))
                    .child(info_row("Система", h.os.clone()))
                    .child(info_row("Процессор", h.cpu_name.clone()))
                    .child(info_row("Логические ядра", h.cores.to_string()))
                    .child(info_row("Память", memory(h.total_memory)))
                    .child(info_row("Время работы", duration(h.uptime)));
                for (i, gpu) in self.sample.gpus.iter().enumerate() {
                    body = body.child(info_row(format!("GPU {i}"), gpu.name.clone()));
                }
                if let Some((mount, total, available)) = &h.storage {
                    body = body.child(info_row(
                        format!("Свободно · {mount}"),
                        format!("{} из {}", memory(*available), memory(*total)),
                    ));
                }
                ("Этот компьютер", body)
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
                    "Событие",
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
                            button("copy", "Копировать", Tone::Normal),
                            Cmd::Copy(full),
                            cx,
                        ))),
                )
            }
            Modal::Connection(socket) => {
                let mut body = col()
                    .child(info_row("Протокол", socket.protocol))
                    .child(info_row("Состояние", socket.state))
                    .child(info_row("Локальный адрес", socket.local.clone()))
                    .child(info_row(
                        "Удалённый адрес",
                        socket.remote.clone().unwrap_or_else(|| "—".into()),
                    ));
                let mut actions = row().mt(px(16.)).gap(px(8.)).child(self.click(
                    "copy-ip",
                    button("copy", "Копировать адрес", Tone::Normal),
                    Cmd::Copy(socket.remote.unwrap_or(socket.local)),
                    cx,
                ));
                if let Some(pid) = socket.pid
                    && let Some(p) = self.sample.by_pid(pid)
                {
                    body = body.child(info_row("Процесс", format!("{} · PID {pid}", p.name)));
                    actions = actions.child(self.click(
                        "to-owner",
                        button("arrow-up-right", "К процессу", Tone::Link),
                        Cmd::ToPid(pid),
                        cx,
                    ));
                }
                ("Сетевое соединение", body.child(actions))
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
                                "Отключить"
                            } else {
                                "Включить"
                            },
                            Tone::Normal,
                        ),
                        Cmd::Modal(Modal::Confirm(Confirm::Startup(item))),
                        cx,
                    )));
                } else {
                    body = body.child(hint("Эта запись доступна только для чтения."));
                }
                ("Автозагрузка", body)
            }
        };
        let panel = col()
            .w(px(504.))
            .max_h(px(self.layout.height - 44.))
            .p(px(22.))
            .gap(px(14.))
            .rounded(px(14.))
            .bg(rgb(WHITE))
            .border_1()
            .border_color(rgb(LINE))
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
            .bg(rgba(0x101c343e))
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
