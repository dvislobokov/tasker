use super::*;
impl Tasker {
    pub(super) fn branch(&self, key: ProcessKey) -> Option<&tree::Branch> {
        let index = self.sample.processes.iter().position(|p| p.key == key)?;
        self.forest.nodes.get(index)
    }

    fn reveal_process(&mut self, key: ProcessKey) {
        let Some(mut i) = self.sample.processes.iter().position(|p| p.key == key) else {
            return;
        };
        while let Some(node) = self.forest.nodes.get(i) {
            if node.count > 1 {
                self.expanded.insert(self.sample.processes[i].key, true);
            }
            let Some(parent) = node.parent else { break };
            i = parent;
        }
        self.rebuild();
        if let Some(position) = self
            .rows
            .iter()
            .position(|i| self.sample.processes[*i].key == key)
        {
            self.selected = Some(key);
            self.scroll.scroll_to_item(position, ScrollStrategy::Center);
        }
    }

    pub(super) fn top(&self) {
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
    pub(super) fn selected_unit(&self) -> Option<&Service> {
        self.services
            .iter()
            .find(|s| Some(&s.name) == self.selected_service.as_ref())
    }
    pub(super) fn rebuild(&mut self) {
        self.rows.clear();
        self.counts = [0; 5];
        let query = &self.query;
        let mut push = |index: usize, group: usize| {
            self.counts[0] += 1;
            if group != 0 {
                self.counts[group] += 1;
            }
            if self.tab == 0 || self.tab == group {
                self.rows.push(index);
            }
        };
        match self.page {
            Page::Processes => {
                let processes = &self.sample.processes;
                let matched = processes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        let matches = p.matches(query)
                            || (self.prefs.process_view == ProcessView::Applications
                                && "docker desktop".contains(query.as_str())
                                && tasker::monitor::docker_component(&p.binary));
                        if (self.filters[0] && p.usage.cpu < 1.)
                            || (self.filters[1] && p.usage.memory < 100 * 1024 * 1024)
                            || (self.filters[2] && p.sockets == 0)
                            || self.state_filter.is_some_and(|paused| paused != p.paused)
                            || self
                                .owner_filter
                                .as_ref()
                                .is_some_and(|user| user != &p.owner)
                            || !matches
                        {
                            None
                        } else {
                            Some(i)
                        }
                    })
                    .collect();
                self.forest = tree::Forest::build(
                    processes,
                    matched,
                    self.prefs.process_view,
                    self.tab,
                    &self.expanded,
                    &self.sample.gpus,
                );
                self.counts[..4].copy_from_slice(&self.forest.counts);
                self.rows = self.forest.rows(processes, self.sort, self.descending);
                if self
                    .selected
                    .is_some_and(|k| !self.rows.iter().any(|i| processes[*i].key == k))
                {
                    self.selected = None;
                }
            }
            Page::Services => {
                for (i, s) in self.services.iter().enumerate() {
                    if s.matches(query) {
                        push(
                            i,
                            match s.state {
                                ServiceState::Running => 1,
                                ServiceState::Failed => 3,
                                _ => 2,
                            },
                        );
                    }
                }
                if !self
                    .rows
                    .iter()
                    .any(|i| Some(&self.services[*i].name) == self.selected_service.as_ref())
                {
                    self.selected_service =
                        self.rows.first().map(|i| self.services[*i].name.clone());
                }
                let unit = self.selected_unit().cloned();
                if unit.as_ref().map(|s| &s.name) != self.log_filter.as_ref().map(|s| &s.name) {
                    self.log_filter = unit;
                    self.events.clear();
                    self.log_error = None;
                    if self.log_filter.is_some() {
                        self.fetch_logs(true);
                    }
                }
            }
            Page::Network => {
                for (i, socket) in self.sample.sockets.iter().enumerate() {
                    if self.socket_pid.is_some_and(|key| {
                        socket.pid != Some(key.pid) || self.sample.process(key).is_none()
                    }) {
                        continue;
                    }
                    if !query.is_empty()
                        && !socket.local.to_lowercase().contains(query)
                        && !socket
                            .remote
                            .as_deref()
                            .is_some_and(|s| s.to_lowercase().contains(query))
                        && !socket.state.to_lowercase().contains(query)
                        && !socket.protocol.to_lowercase().contains(query)
                        && !socket
                            .pid
                            .and_then(|pid| self.sample.by_pid(pid))
                            .is_some_and(|p| p.matches(query))
                    {
                        continue;
                    }
                    push(i, if socket.protocol == "TCP" { 1 } else { 2 });
                }
            }
            Page::Startup => {
                for (i, item) in self.startups.iter().enumerate() {
                    if !query.is_empty()
                        && !item.name.to_lowercase().contains(query)
                        && !item.key.to_lowercase().contains(query)
                        && !item.command.to_lowercase().contains(query)
                        && !item.source.to_lowercase().contains(query)
                    {
                        continue;
                    }
                    // Separate scheduler jobs from the app counts in Windows Task Manager.
                    #[cfg(windows)]
                    if item.scheduled() {
                        self.counts[3] += 1;
                        if self.tab == 3 {
                            self.rows.push(i);
                        }
                        continue;
                    }
                    self.counts[0] += 1;
                    #[cfg(windows)]
                    if !item.known_state() {
                        if self.tab == 0 {
                            self.rows.push(i);
                        }
                        continue;
                    }
                    let group = if item.enabled { 1 } else { 2 };
                    self.counts[group] += 1;
                    if self.tab == 0 || self.tab == group {
                        self.rows.push(i);
                    }
                }
            }
            Page::Journal => {
                for (i, entry) in self.events.iter().enumerate() {
                    if entry.matches(query, None) {
                        push(
                            i,
                            match entry.level {
                                Level::Error => 1,
                                Level::Warn => 2,
                                Level::Info => 3,
                            },
                        );
                    }
                }
            }
            Page::Environments => {
                for (i, item) in self.environments.inventory.entries.iter().enumerate() {
                    if item.matches(query) {
                        self.rows.push(i);
                    }
                }
            }
            Page::Performance => {}
        }
        if self.page == Page::Network && self.socket_pid.is_none() {
            let query = &self.query;
            let processes = &self.sample.processes;
            for (i, p) in processes.iter().enumerate() {
                if p.usage.network.is_some() && p.matches(query) {
                    self.counts[4] += 1;
                    if self.tab == 4 {
                        self.rows.push(i);
                    }
                }
            }
            if self.tab == 4 {
                self.rows.sort_unstable_by(|&a, &b| {
                    let rate = |i: usize| processes[i].usage.network.unwrap_or_default();
                    rate(b)
                        .total_cmp(&rate(a))
                        .then(processes[a].key.cmp(&processes[b].key))
                });
            }
            for (i, n) in self.sample.interfaces.iter().enumerate() {
                if query.is_empty()
                    || n.name.to_lowercase().contains(query)
                    || n.address.to_lowercase().contains(query)
                {
                    self.counts[3] += 1;
                    if self.tab == 3 {
                        self.rows.push(i);
                    }
                }
            }
        }
    }

    fn fetch_logs(&mut self, clear: bool) {
        if clear {
            self.events.clear();
            self.log_scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
        self.log_id += 1;
        self.log_busy = true;
        self.last_log_refresh = Instant::now();
        self.workers.events(self.log_id, self.log_filter.clone());
    }
    fn fetch_services(&mut self) {
        if self.services_busy {
            return;
        }
        self.services_busy = true;
        self.last_service_refresh = Instant::now();
        self.workers.request(Job::Services);
    }
    fn reload(&mut self, cx: &mut Context<Self>) {
        match self.page {
            Page::Environments => self.fetch_environments(cx),
            Page::Services => {
                self.fetch_services();
                if self.selected_service.is_some() {
                    self.fetch_logs(false);
                }
            }
            Page::Startup => {
                self.startup_busy = true;
                self.workers.request(Job::Startup);
            }
            Page::Journal => self.fetch_logs(false),
            _ => self.workers.refresh(),
        }
    }

    pub(super) fn receive(&mut self, update: Update, cx: &mut Context<Self>) {
        match update {
            Update::Sample(now, snapshot) => {
                self.history.push(now, &snapshot);
                if self
                    .drive
                    .is_some_and(|id| !snapshot.drives.iter().any(|d| d.id == id))
                {
                    self.drive = None;
                }
                if !snapshot.gpus.iter().any(|g| Some(g.id) == self.gpu) {
                    self.gpu = snapshot
                        .gpus
                        .iter()
                        .max_by_key(|g| (g.busy.is_some(), g.capacity))
                        .map(|g| g.id);
                    if self.metric == Metric::Gpu {
                        self.comparison = None;
                    }
                }
                self.sample = snapshot;
                #[cfg(windows)]
                if self.tcp.as_ref().is_some_and(|s| !s.active()) {
                    self.tcp = None;
                    self.report(tr::tcp_unavailable(), true, cx);
                }
                if !self.expanded.is_empty() {
                    let active = self
                        .sample
                        .processes
                        .iter()
                        .map(|p| p.key)
                        .collect::<std::collections::HashSet<_>>();
                    self.expanded.retain(|key, _| active.contains(key));
                }
                if matches!(self.popup,Some((Popup::Row(id),_)) if self.sample.process(id).is_none())
                {
                    self.popup = None;
                }
                #[cfg(windows)]
                self.load_icons(cx);
                self.ready = true;
                self.monitor_error = None;
                if !self.paused {
                    if self.page == Page::Environments
                        && self.modal.is_none()
                        && !self.busy
                        && self.environments.due()
                    {
                        self.fetch_environments(cx);
                    }
                    if matches!(self.modal, Some(Modal::Temperatures)) {
                        self.refresh_temperatures(false, cx);
                    }
                    if self.page == Page::Services
                        && self.last_service_refresh.elapsed() >= Duration::from_secs(8)
                    {
                        self.fetch_services();
                    }
                    if (self.page == Page::Journal
                        || self.page == Page::Services && self.selected_service.is_some())
                        && !self.log_busy
                        && self.last_log_refresh.elapsed() >= Duration::from_secs(8)
                    {
                        self.fetch_logs(false);
                    }
                }
                if !matches!(self.page, Page::Processes | Page::Network) {
                    return;
                }
            }
            Update::Services(result) => {
                self.services_busy = false;
                match result {
                    Ok(rows) => {
                        self.services = rows;
                        self.services_error = None;
                    }
                    Err(err) => self.services_error = Some(err),
                }
                if self.page != Page::Services {
                    return;
                }
            }
            Update::Startup(result) => {
                self.startup_busy = false;
                match result {
                    Ok(list) => {
                        self.startups = list.entries;
                        self.startup_unavailable = list.unavailable;
                        self.startup_error = None;
                        #[cfg(windows)]
                        self.load_icons(cx);
                    }
                    Err(err) => self.startup_error = Some(err),
                }
                if self.page != Page::Startup {
                    return;
                }
            }
            Update::Events(id, result) => {
                if self.log_id != id {
                    return;
                }
                self.log_busy = false;
                match result {
                    Ok(entries) => {
                        self.events = entries;
                        self.log_error = None;
                    }
                    Err(err) => {
                        self.events.clear();
                        self.log_error = Some(err);
                    }
                }
                if self.page != Page::Journal {
                    return;
                }
            }
            #[cfg(windows)]
            Update::Shortcut { active, result } => {
                self.shortcut_active = active;
                self.shortcut_pending = false;
                if let Err(message) = result {
                    self.report(message, true, cx);
                }
                if self.page == Page::Startup && !self.startup_busy {
                    self.startup_busy = true;
                    self.workers.request(Job::Startup);
                }
                return;
            }
            #[cfg(windows)]
            Update::TcpSession(result) => {
                self.busy = false;
                match result {
                    Ok(session) => {
                        self.tcp = Some(session);
                        self.workers.refresh();
                    }
                    Err(message) => self.report(message, true, cx),
                }
                return;
            }
            Update::Done(result) => {
                self.busy = false;
                if self.page == Page::Environments {
                    self.fetch_environments(cx);
                }
                match result {
                    Ok(text) => self.report(text, false, cx),
                    Err(err) => self.report(err, true, cx),
                }
                return;
            }
            Update::Error(err) => {
                if !self.ready {
                    self.monitor_error = Some(err.clone());
                }
                self.report(err, true, cx);
                return;
            }
        }
        self.rebuild();
    }

    pub(super) fn report(&mut self, text: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.notice_id += 1;
        let id = self.notice_id;
        self.notice = Some((text.into(), error, id));
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_secs(if error { 8 } else { 3 })).await;
            let _ = this.update(cx, |this, cx| {
                if this.notice.as_ref().is_some_and(|v| v.2 == id) {
                    this.notice = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn search_for(&mut self, value: String, cx: &mut Context<Self>) {
        self.query = value.trim().to_lowercase();
        let placeholder = self.page.placeholder();
        self.search.update(cx, |field, cx| {
            field.placeholder = placeholder.into();
            field.set(value, cx);
        });
        self.rebuild();
        self.top();
    }
    fn go(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.tab = 0;
        self.selected = None;
        self.socket_pid = None;
        self.modal = None;
        self.popup = None;
        self.focus.focus(window);
        self.scroll = UniformListScrollHandle::new();
        if page == Page::Journal {
            self.log_filter = None;
            self.events.clear();
        }
        self.search_for(String::new(), cx);
        if matches!(
            page,
            Page::Services | Page::Journal | Page::Startup | Page::Environments
        ) {
            self.reload(cx);
        }
    }
    fn save(&self) {
        self.workers.save_preferences(self.prefs.clone());
    }
    fn choose(&self, cx: &mut Context<Self>) {
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr::choose().into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = response.await
                && let Some(path) = paths.first()
            {
                let _ = this.update(cx, |this, cx| {
                    this.program.update(cx, |field, cx| {
                        field.set(path.to_string_lossy().to_string(), cx)
                    });
                    cx.notify();
                });
            }
        })
        .detach();
    }
    fn export(&mut self, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            self.report(tr::no_export_entries(), true, cx);
            return;
        }
        let dir = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let response = cx.prompt_for_new_path(&dir, Some("tasker.log"));
        let mut lines = String::new();
        for index in &self.rows {
            let e = &self.events[*index];
            lines.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                e.time(true),
                e.level.label(),
                e.source,
                e.message.replace(['\r', '\n', '\t'], " ")
            ));
        }
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = response.await {
                let _ = this.update(cx, |this, _| this.workers.request(Job::Export(path, lines)));
            }
        })
        .detach();
    }
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            self.report(tr::wait_previous(), false, cx);
            return;
        }
        let Some(Modal::Confirm(confirmation)) = self.modal.take() else {
            return;
        };
        let action = match confirmation {
            Confirm::Process(key, _, action) => {
                if self.sample.process(key).is_none_or(|p| p.protected) {
                    self.report(tr::protected_or_ended(), true, cx);
                    return;
                }
                Job::Process(key, action)
            }
            #[cfg(windows)]
            Confirm::EnableTcp => Job::EnableTcp,
            Confirm::Service(item, action) => Job::Service(item.name, action),
            Confirm::Container(id, _, operation) => Job::Container(id, operation),
            Confirm::Startup(item) => {
                let on = !item.enabled;
                Job::SetStartup(item, on)
            }
        };
        self.busy = true;
        self.workers.request(action);
        self.focus.focus(window);
    }
    pub(super) fn act(
        &mut self,
        cmd: Cmd,
        point: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.popup.take();
        if matches!(self.modal, Some(Modal::Environment(_)))
            && matches!(cmd, Cmd::Close | Cmd::Modal(_))
        {
            self.environments.clear_details();
        }
        if matches!(self.modal, Some(Modal::Palette)) && !matches!(cmd, Cmd::Modal(Modal::Palette))
        {
            self.palette = Default::default();
        }
        if matches!(
            self.modal,
            Some(Modal::Process(_) | Modal::Temperatures | Modal::FileUsers)
        ) && matches!(
            cmd,
            Cmd::Go(_) | Cmd::ToPid(_) | Cmd::Sockets(_) | Cmd::Compare(_)
        ) {
            self.inspection = Default::default();
        }
        match cmd {
            Cmd::Go(page) => self.go(page, window, cx),
            Cmd::Backend(backend) => {
                if self.environments.backend != backend {
                    self.environments = environments::Environments::new(backend);
                }
                self.go(Page::Environments, window, cx);
            }
            Cmd::Collapse => {
                self.prefs.collapsed = !self.prefs.collapsed;
                self.save();
            }
            Cmd::Pause => {
                self.paused = !self.paused;
                self.workers.set_interval(self.prefs.interval, self.paused);
                if !self.paused
                    && matches!(
                        self.page,
                        Page::Startup | Page::Services | Page::Journal | Page::Environments
                    )
                {
                    self.reload(cx);
                }
            }
            Cmd::Refresh => self.reload(cx),
            Cmd::Search => self
                .search
                .update(cx, |field, cx| field.select_all(window, cx)),
            Cmd::Clear => self.search_for(String::new(), cx),
            Cmd::Close => {
                self.modal = None;
                self.inspection = Default::default();
                self.program
                    .update(cx, |field, cx| field.set(String::new(), cx));
                self.focus.focus(window);
            }
            Cmd::Dismiss => self.notice = None,
            Cmd::Deselect => self.selected = None,
            Cmd::Tab(index) => {
                self.tab = index;
                self.rebuild();
                self.top();
            }
            Cmd::Sort(col) => {
                self.descending = if self.sort == col {
                    !self.descending
                } else {
                    !matches!(col, Sort::Name | Sort::Owner | Sort::Pid)
                };
                self.sort = col;
                self.rebuild();
                self.top();
            }
            Cmd::Menu(popup) => {
                self.menu_selection = None;
                self.menu_scroll.set_offset(Point::default());
                if let Popup::Row(key) = popup {
                    self.selected = Some(key);
                }
                self.popup = Some((popup, point));
                self.focus.focus(window);
            }
            Cmd::Modal(modal) => {
                self.focus.focus(window);
                self.inspection = Default::default();
                match &modal {
                    #[cfg(windows)]
                    Modal::Settings if !self.shortcut_pending => {
                        self.shortcut_pending = true;
                        self.workers.request(Job::Shortcut(None));
                    }
                    Modal::Process(key) => self.inspect_process(*key, cx),
                    Modal::Temperatures => self.refresh_temperatures(true, cx),
                    Modal::Environment(id) => self.inspect_environment(id, cx),
                    _ => {}
                }
                if matches!(modal, Modal::Palette) {
                    self.fetch_services();
                    if !self.startup_busy {
                        self.startup_busy = true;
                        self.workers.request(Job::Startup);
                    }
                }
                if matches!(modal, Modal::Sources) && self.services.is_empty() {
                    self.fetch_services();
                }
                if matches!(
                    modal,
                    Modal::Launch
                        | Modal::Sources
                        | Modal::Pins
                        | Modal::Palette
                        | Modal::FileUsers
                ) {
                    self.program.update(cx, |field, cx| {
                        field.placeholder = match modal {
                            Modal::Palette => tr::global_placeholder(),
                            Modal::FileUsers => tr::file_path(),
                            Modal::Sources => tr::service_search(),
                            Modal::Pins => tr::app_search(),
                            _ => tr::program_placeholder(),
                        }
                        .into();
                        field.set(String::new(), cx);
                        field.focus.focus(window);
                    });
                }
                self.modal = Some(modal);
                if matches!(self.modal, Some(Modal::Palette)) {
                    self.update_palette(true, cx);
                }
            }
            Cmd::Accept => self.accept(window, cx),
            Cmd::Choose => self.choose(cx),
            Cmd::ChooseFile => self.choose_file(cx),
            Cmd::LookupFile => {
                let value = self.program.read(cx).text.trim().trim_matches('"');
                if value.is_empty() {
                    self.choose_file(cx);
                } else {
                    self.inspect_file(value.into(), cx);
                }
            }
            Cmd::InspectFile(path) => {
                self.focus.focus(window);
                self.modal = Some(Modal::FileUsers);
                self.inspect_file(path, cx);
            }
            Cmd::ShowArguments => self.inspection.show_arguments = true,
            Cmd::Launch => {
                let path = self.program.read(cx).text.trim().to_owned();
                if path.is_empty() {
                    self.report(tr::specify_program(), true, cx);
                } else if !self.busy {
                    self.busy = true;
                    self.workers.request(Job::Launch(path));
                    self.modal = None;
                    self.focus.focus(window);
                }
            }
            Cmd::Export => self.export(cx),
            Cmd::Copy(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.report(tr::copied(), false, cx);
            }
            Cmd::Theme(mode) => {
                if self.prefs.theme != mode {
                    self.prefs.theme = mode;
                    theme::apply(mode, window);
                    self.save();
                }
            }
            Cmd::Interval(v) => {
                self.prefs.interval = v;
                self.save();
                self.workers.set_interval(v, self.paused);
            }
            Cmd::Column(i) => {
                self.prefs.columns = self.process_columns();
                self.io_columns = false;
                self.prefs.columns[i] = !self.prefs.columns[i];
                self.popup = old;
                self.save();
            }
            Cmd::ResetColumns => {
                self.io_columns = false;
                self.prefs.columns.fill(true);
                self.save();
            }
            Cmd::View(view) => {
                self.prefs.process_view = view;
                self.expanded.clear();
                self.rebuild();
                self.top();
                self.save();
            }
            Cmd::ToggleBranch(key) => {
                if let Some(open) = self.branch(key).filter(|b| b.count > 1).map(|b| b.open) {
                    self.expanded.insert(key, !open);
                    self.selected = Some(key);
                    self.focus.focus(window);
                    self.rebuild();
                }
            }
            Cmd::ExpandBranches(open) => {
                for (p, b) in self.sample.processes.iter().zip(&self.forest.nodes) {
                    if b.count > 1 {
                        self.expanded.insert(p.key, open);
                    }
                }
                self.rebuild();
                self.top();
            }
            #[cfg(windows)]
            Cmd::Shortcut => {
                if !self.shortcut_pending {
                    self.shortcut_pending = true;
                    self.workers
                        .request(Job::Shortcut(Some(!self.shortcut_active)));
                }
            }
            Cmd::Compact => {
                self.prefs.compact = !self.prefs.compact;
                self.save();
            }
            Cmd::Bars => {
                self.prefs.bars = !self.prefs.bars;
                self.save();
            }
            Cmd::Filter(i) => {
                self.filters[i] = !self.filters[i];
                self.popup = old;
                self.rebuild();
                self.top();
            }
            Cmd::ByOwner(user) => {
                self.owner_filter = user;
                self.rebuild();
                self.top();
            }
            Cmd::ByState(paused) => {
                self.state_filter = paused;
                self.popup = old;
                self.rebuild();
                self.top();
            }
            Cmd::ResetFilters => {
                self.filters = [false; 3];
                self.owner_filter = None;
                self.state_filter = None;
                self.rebuild();
                self.top();
            }
            Cmd::Select(key) => {
                self.selected = Some(key);
                self.focus.focus(window);
            }
            Cmd::Pin(key) => {
                if let Some(p) = self.sample.process(key) {
                    let id = p.pin_id();
                    if self.prefs.pins.contains(&id) {
                        self.prefs.pins.retain(|v| *v != id);
                    } else {
                        self.prefs.pins.push(id);
                    }
                    self.save();
                }
            }
            Cmd::Unpin(id) => {
                self.prefs.pins.retain(|v| *v != id);
                self.save();
            }
            Cmd::ToPid(pid) => {
                self.filters = [false; 3];
                self.owner_filter = None;
                self.state_filter = None;
                self.go(Page::Processes, window, cx);
                if let Some(key) = self.sample.by_pid(pid).map(|p| p.key) {
                    self.reveal_process(key);
                } else {
                    self.report(tr::already_exited(), true, cx);
                }
            }
            Cmd::Compare(key) => {
                self.modal = None;
                if self.page != Page::Performance {
                    self.go(Page::Performance, window, cx);
                    if self.metric == Metric::Network
                        && !key.is_some_and(|k| self.sample.transfers.contains_key(&k))
                    {
                        self.metric = Metric::Cpu;
                    }
                }
                self.comparison = key;
                self.graph_open = true;
                if self.metric == Metric::Disk && key.is_some() {
                    self.drive = None;
                }
            }
            Cmd::Metric(metric) => {
                if self.metric == Metric::Disk && metric != Metric::Disk {
                    self.comparison = None;
                }
                self.metric = metric;
                self.graph_cursor = None;
                if matches!(metric, Metric::Network | Metric::Gpu | Metric::Disk) {
                    self.comparison = None;
                }
            }
            Cmd::Drive(id) => {
                self.drive = id;
                self.comparison = None;
                self.graph_cursor = None;
            }
            Cmd::IoSort(sort) => self.io_sort = sort,
            Cmd::IoProcesses => {
                self.sort = self.io_sort;
                self.descending = true;
                self.io_columns = true;
                self.filters.fill(false);
                self.state_filter = None;
                self.owner_filter = None;
                self.go(Page::Processes, window, cx);
            }
            Cmd::Gpu(id) => {
                self.gpu = Some(id);
                self.metric = Metric::Gpu;
                self.graph_cursor = None;
                self.comparison = None;
            }
            Cmd::Period(period) => self.period = period,
            Cmd::Graph => self.graph_open = !self.graph_open,
            #[cfg(windows)]
            Cmd::StopTcp => {
                self.tcp = None;
            }
            Cmd::NetworkGraph => {
                self.go(Page::Performance, window, cx);
                self.metric = Metric::Network;
                self.comparison = None;
                self.graph_open = true;
            }
            Cmd::Sockets(key) => {
                self.go(Page::Network, window, cx);
                self.socket_pid = Some(key);
                self.rebuild();
            }
            Cmd::Service(name) => {
                if matches!(self.modal, Some(Modal::Palette)) {
                    self.go(Page::Services, window, cx);
                    if let Some(position) = self
                        .rows
                        .iter()
                        .position(|&i| self.services[i].name == name)
                    {
                        self.scroll.scroll_to_item(position, ScrollStrategy::Center);
                    }
                }
                self.selected_service = Some(name);
                self.log_level = None;
                self.rebuild();
                self.focus.focus(window);
            }
            Cmd::Journal(service) => {
                self.modal = None;
                self.page = Page::Journal;
                self.tab = 0;
                self.log_filter = service;
                self.log_level = None;
                self.events.clear();
                self.fetch_logs(true);
                self.search_for(String::new(), cx);
                self.focus.focus(window);
            }
            Cmd::Level(level) => {
                self.log_level = level;
                self.log_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
        }
        cx.notify();
    }

    pub(super) fn key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        let cmd = m.control || m.platform;
        let key = ev.keystroke.key.as_str();
        let search = self.search.read(cx).focus.is_focused(window);
        if let Some((popup, at)) = self.popup
            && key != "escape"
        {
            let (_, entries) = self.menu_entries(popup);
            let count = entries.len();
            if count == 0 {
                self.popup = None;
                cx.notify();
                return;
            }
            match key {
                "up" | "down" | "home" | "end" | "tab" => {
                    let index = match key {
                        "home" => 0,
                        "end" => count - 1,
                        _ if key == "up" || key == "tab" && m.shift => self
                            .menu_selection
                            .map_or(count - 1, |i| (i + count - 1) % count),
                        _ => self.menu_selection.map_or(0, |i| (i + 1) % count),
                    };
                    self.menu_selection = Some(index);
                    self.menu_scroll.scroll_to_item(index);
                    cx.notify();
                }
                "enter" | "space" if !ev.is_held => {
                    if let Some(entry) = entries.get(self.menu_selection.unwrap_or(0)) {
                        self.act(entry.3.clone(), at, window, cx);
                    }
                }
                _ => {}
            }
            cx.stop_propagation();
            return;
        }
        let action = if key == "escape" {
            if self.modal.is_some() || self.popup.is_some() {
                Cmd::Close
            } else if !self.query.is_empty() {
                Cmd::Clear
            } else {
                self.focus.focus(window);
                self.selected = None;
                cx.notify();
                return;
            }
        } else if let Some(dialog) = self.modal.as_ref() {
            match (key, dialog) {
                ("up" | "down" | "tab", Modal::Palette) => {
                    self.palette.step(key == "up" || key == "tab" && m.shift);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                ("enter", Modal::Palette) if !ev.is_held => {
                    let Some(action) = self.palette.selected() else {
                        return;
                    };
                    action
                }
                ("left" | "right", Modal::Settings) if !ev.is_held => {
                    Cmd::Theme(theme::adjacent(self.prefs.theme, key == "right"))
                }
                ("enter", Modal::Settings) if !ev.is_held => Cmd::Close,
                ("enter", Modal::FileUsers) if !ev.is_held => Cmd::LookupFile,
                ("enter", Modal::Launch) => Cmd::Launch,
                ("enter", Modal::Confirm(_)) if !ev.is_held => Cmd::Accept,
                _ => return,
            }
        } else if m.alt
            && key
                .parse::<usize>()
                .is_ok_and(|i| (1..=Page::ALL.len()).contains(&i))
        {
            Cmd::Go(Page::ALL[key.parse::<usize>().unwrap() - 1])
        } else {
            match key {
                "k" if cmd => Cmd::Modal(Modal::Palette),
                "f" if cmd && self.page != Page::Performance => Cmd::Search,
                "," if cmd => Cmd::Modal(Modal::Settings),
                "enter" if cmd => Cmd::Modal(Modal::Launch),
                "f5" => Cmd::Refresh,
                "space" if !search && !ev.is_held => Cmd::Pause,
                "f1" => Cmd::Modal(Modal::Shortcuts),
                "left" | "right" if self.page == Page::Processes && !search => {
                    let Some(key_id) = self.selected else { return };
                    let Some(at) = self
                        .rows
                        .iter()
                        .position(|&i| self.sample.processes[i].key == key_id)
                    else {
                        return;
                    };
                    let branch = &self.forest.nodes[self.rows[at]];
                    if (key == "right" && branch.folded()) || (key == "left" && branch.open) {
                        Cmd::ToggleBranch(key_id)
                    } else {
                        let destination = if key == "left" {
                            branch
                                .parent
                                .and_then(|parent| self.rows.iter().position(|&i| i == parent))
                        } else {
                            branch.open.then_some(at + 1)
                        };
                        let Some(i) = destination.filter(|&i| i < self.rows.len()) else {
                            return;
                        };
                        self.scroll.scroll_to_item(i, ScrollStrategy::Center);
                        Cmd::Select(self.sample.processes[self.rows[i]].key)
                    }
                }
                "f10" if m.shift && self.page == Page::Processes && self.selected.is_some() => {
                    if let Some(key) = self.selected {
                        let at = gpui::point(
                            px(self.layout.rail + self.layout.pad + 100.),
                            px(self.layout.height * 0.35),
                        );
                        self.act(Cmd::Menu(Popup::Row(key)), at, window, cx);
                        cx.stop_propagation();
                    }
                    return;
                }
                "up" | "down"
                    if !self.rows.is_empty()
                        && matches!(self.page, Page::Processes | Page::Services) =>
                {
                    let current = self.rows.iter().position(|i| {
                        if self.page == Page::Processes {
                            Some(self.sample.processes[*i].key) == self.selected
                        } else {
                            Some(&self.services[*i].name) == self.selected_service.as_ref()
                        }
                    });
                    let index = current.map_or(0, |i| {
                        if key == "up" {
                            i.saturating_sub(1)
                        } else {
                            (i + 1).min(self.rows.len() - 1)
                        }
                    });
                    self.scroll.scroll_to_item(index, ScrollStrategy::Center);
                    if self.page == Page::Processes {
                        Cmd::Select(self.sample.processes[self.rows[index]].key)
                    } else {
                        Cmd::Service(self.services[self.rows[index]].name.clone())
                    }
                }
                "enter" if self.page == Page::Processes => {
                    let Some(k) = self
                        .selected
                        .or_else(|| self.rows.first().map(|i| self.sample.processes[*i].key))
                    else {
                        return;
                    };
                    if self.branch(k).is_some_and(tree::Branch::folded) {
                        Cmd::ToggleBranch(k)
                    } else {
                        Cmd::Modal(Modal::Process(k))
                    }
                }
                "delete" if self.page == Page::Processes && !search => {
                    let Some(p) = self
                        .selected
                        .and_then(|k| self.sample.process(k))
                        .filter(|p| {
                            !p.protected && !self.branch(p.key).is_some_and(tree::Branch::folded)
                        })
                    else {
                        return;
                    };
                    Cmd::Modal(Modal::Confirm(Confirm::Process(
                        p.key,
                        p.name.clone(),
                        ProcessAction::Terminate,
                    )))
                }
                _ => return,
            }
        };
        self.act(action, Point::default(), window, cx);
        cx.stop_propagation();
    }
}
