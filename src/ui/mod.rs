mod chrome;
mod disks;
mod environments;
mod icons;
mod input;
mod inspection;
mod logic;
mod overlays;
mod palette;
mod performance;
mod processes;
mod scrollbar;
mod shell;
mod style;
mod theme;
mod tree;
mod views;

use gpui::{prelude::*, *};
use include_dir::{Dir, include_dir};
use input::Input;
use std::borrow::Cow;
use std::time::{Duration, Instant};
use style::*;
use tasker::{
    data::{Event as LogEntry, *},
    environments::{Backend, Operation},
    i18n::{self, text as tr},
    prefs::{Preferences, ProcessView, ThemeMode},
    worker::{Action as Job, Update, Workers},
};
use theme::*;

static ASSETS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/assets");
struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ASSETS
            .get_file(path)
            .map(|file| Cow::Borrowed(file.contents())))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ASSETS
            .get_dir(path)
            .map(|d| {
                d.files()
                    .map(|f| SharedString::from(f.path().to_string_lossy().into_owned()))
                    .collect()
            })
            .unwrap_or_default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Processes,
    Performance,
    Services,
    Network,
    Startup,
    Journal,
    Environments,
}
impl Page {
    const ALL: [Self; 7] = [
        Self::Processes,
        Self::Performance,
        Self::Services,
        Self::Network,
        Self::Startup,
        Self::Journal,
        Self::Environments,
    ];
    fn title(self) -> &'static str {
        match self {
            Self::Processes => tr::processes(),
            Self::Performance => tr::performance(),
            Self::Services => tr::services(),
            Self::Network => tr::network(),
            Self::Startup => tr::startup(),
            Self::Journal => tr::journal(),
            Self::Environments => tr::environments(),
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Processes => "list-tree",
            Self::Performance => "activity",
            Self::Services => "layers",
            Self::Network => "network",
            Self::Startup => "rocket",
            Self::Journal => "scroll-text",
            Self::Environments => "component",
        }
    }
    fn placeholder(self) -> &'static str {
        match self {
            Self::Processes => tr::process_search(),
            Self::Services => tr::service_search(),
            Self::Network => tr::network_search(),
            Self::Startup => tr::app_or_path(),
            Self::Journal => tr::log_search(),
            Self::Environments => tr::environment_search(),
            Self::Performance => "",
        }
    }
}

#[derive(Clone, Copy)]
struct Layout {
    width: f32,
    height: f32,
    rail: f32,
    pad: f32,
    content: f32,
    collapsed: bool,
    custom_frame: bool,
}
impl Layout {
    fn at(width: f32, height: f32, collapsed: bool) -> Self {
        let collapsed = collapsed || width < 960.;
        let rail = if collapsed {
            64.
        } else if width < 1100. {
            208.
        } else if width < 1240. {
            224.
        } else {
            240.
        };
        let pad = if width < 1100. {
            16.
        } else if width < 1240. {
            24.
        } else {
            32.
        };
        Self {
            width,
            height,
            rail,
            pad,
            content: width - rail - pad * 2.,
            collapsed,
            custom_frame: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Name,
    Pid,
    Owner,
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
    Read,
    Write,
}
impl Sort {
    fn title(self) -> &'static str {
        match self {
            Self::Name => tr::process_name(),
            Self::Pid => "PID",
            Self::Owner => tr::user(),
            Self::Cpu => tr::cpu(),
            Self::Memory => tr::memory(),
            Self::Disk => tr::disk(),
            Self::Network => tr::network(),
            Self::Gpu => "GPU",
            Self::Read => tr::read(),
            Self::Write => tr::write(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Popup {
    ProcessView,
    Filters,
    Owners,
    Columns,
    Interval,
    Row(ProcessKey),
    Level,
}
#[derive(Clone)]
enum Confirm {
    Process(ProcessKey, String, ProcessAction),
    Service(Service, ServiceAction),
    Container(String, String, Operation),
    #[cfg(windows)]
    EnableTcp,
    Startup(Startup),
}
#[derive(Clone)]
enum Modal {
    Palette,
    FileUsers,
    Temperatures,
    Environment(String),
    Settings,
    Sources,
    Shortcuts,
    Device,
    Launch,
    Pins,
    Process(ProcessKey),
    Service(Service),
    Log(LogEntry),
    Connection(Socket),
    Startup(Startup),
    Confirm(Confirm),
}
#[derive(Clone)]
enum Cmd {
    Go(Page),
    Backend(Backend),
    Collapse,
    Refresh,
    Pause,
    Search,
    Clear,
    Tab(usize),
    Sort(Sort),
    Close,
    Dismiss,
    Deselect,
    Menu(Popup),
    Modal(Modal),
    Accept,
    Choose,
    ChooseFile,
    LookupFile,
    InspectFile(std::path::PathBuf),
    ShowArguments,
    Launch,
    Export,
    Copy(String),
    Theme(ThemeMode),
    Interval(u64),
    Column(usize),
    Compact,
    Bars,
    #[cfg(windows)]
    Shortcut,
    ResetColumns,
    View(ProcessView),
    ToggleBranch(ProcessKey),
    ExpandBranches(bool),
    Filter(usize),
    ByOwner(Option<String>),
    ByState(Option<bool>),
    ResetFilters,
    Select(ProcessKey),
    Pin(ProcessKey),
    Unpin(String),
    ToPid(u32),
    Compare(Option<ProcessKey>),
    Metric(Metric),
    Gpu(GpuId),
    Drive(Option<u64>),
    IoSort(Sort),
    IoProcesses,
    Period(u64),
    Graph,
    Service(String),
    Journal(Option<Service>),
    Level(Option<Level>),
    Sockets(ProcessKey),
    NetworkGraph,
    #[cfg(windows)]
    StopTcp,
}

struct Tasker {
    workers: Workers,
    focus: FocusHandle,
    search: Entity<Input>,
    program: Entity<Input>,
    palette: palette::Palette,
    inspection: inspection::Inspection,
    environments: environments::Environments,
    prefs: Preferences,
    layout: Layout,
    page: Page,
    sample: Box<Sample>,
    #[cfg(windows)]
    program_icons: icons::ProgramIcons,
    history: History,
    ready: bool,
    paused: bool,
    query: String,
    tab: usize,
    counts: [usize; 5],
    rows: Vec<usize>,
    forest: tree::Forest,
    expanded: std::collections::HashMap<ProcessKey, bool>,
    scroll: UniformListScrollHandle,
    log_scroll: UniformListScrollHandle,
    drag: Option<scrollbar::Drag>,
    #[cfg(target_os = "linux")]
    title_press: Option<Point<Pixels>>,
    selected: Option<ProcessKey>,
    sort: Sort,
    descending: bool,
    filters: [bool; 3],
    owner_filter: Option<String>,
    state_filter: Option<bool>,
    metric: Metric,
    gpu: Option<GpuId>,
    drive: Option<u64>,
    io_sort: Sort,
    io_columns: bool,
    period: u64,
    graph_open: bool,
    graph_cursor: Option<f32>,
    comparison: Option<ProcessKey>,
    socket_pid: Option<ProcessKey>,
    #[cfg(windows)]
    tcp: Option<tasker::platform::TcpSession>,
    #[cfg(windows)]
    shortcut_active: bool,
    #[cfg(windows)]
    shortcut_pending: bool,
    services: Vec<Service>,
    selected_service: Option<String>,
    services_busy: bool,
    services_error: Option<String>,
    startups: Vec<Startup>,
    startup_busy: bool,
    startup_error: Option<String>,
    startup_unavailable: Vec<String>,
    events: Vec<LogEntry>,
    log_id: u64,
    log_filter: Option<Service>,
    log_level: Option<Level>,
    log_busy: bool,
    log_error: Option<String>,
    last_service_refresh: Instant,
    last_log_refresh: Instant,
    popup: Option<(Popup, Point<Pixels>)>,
    menu_selection: Option<usize>,
    menu_scroll: ScrollHandle,
    modal: Option<Modal>,
    busy: bool,
    notice: Option<(String, bool, u64)>,
    notice_id: u64,
    monitor_error: Option<String>,
}

impl Tasker {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = Preferences::load();
        theme::apply(prefs.theme, window);
        cx.observe_window_appearance(window, |this, window, cx| {
            if this.prefs.theme == ThemeMode::System && theme::apply(this.prefs.theme, window) {
                cx.notify();
            }
        })
        .detach();
        let (workers, events) = Workers::start(prefs.interval);
        #[cfg(windows)]
        workers.request(Job::Shortcut(None));
        let focus = cx.focus_handle();
        focus.focus(window);
        let search = cx.new(|cx| Input::new(Page::Processes.placeholder(), cx));
        let program = cx.new(|cx| Input::new(tr::program_placeholder(), cx));
        cx.subscribe(&program, |this, _, _: &input::Changed, cx| {
            if matches!(this.modal, Some(Modal::Palette)) {
                this.update_palette(true, cx);
            } else if matches!(this.modal, Some(Modal::FileUsers)) {
                this.inspection = Default::default();
            }
            cx.notify()
        })
        .detach();
        cx.subscribe(&search, |this, field, _: &input::Changed, cx| {
            this.query = field.read(cx).text.trim().to_lowercase();
            this.rebuild();
            this.top();
            cx.notify();
        })
        .detach();
        cx.spawn(async move |this, cx| {
            while let Ok(update) = events.recv().await {
                if this
                    .update(cx, |this, cx| {
                        this.receive(update, cx);
                        if matches!(this.modal, Some(Modal::Palette)) {
                            this.update_palette(false, cx);
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            workers,
            focus,
            search,
            program,
            palette: Default::default(),
            inspection: Default::default(),
            environments: Default::default(),
            prefs,
            layout: Layout::at(1440., 900., false),
            page: Page::Processes,
            sample: Box::default(),
            history: History::default(),
            ready: false,
            paused: false,
            #[cfg(windows)]
            program_icons: Default::default(),
            query: String::new(),
            tab: 0,
            counts: [0; 5],
            rows: Vec::new(),
            forest: tree::Forest::default(),
            expanded: std::collections::HashMap::new(),
            scroll: UniformListScrollHandle::new(),
            log_scroll: UniformListScrollHandle::new(),
            drag: None,
            #[cfg(target_os = "linux")]
            title_press: None,
            selected: None,
            sort: Sort::Cpu,
            descending: true,
            filters: [false; 3],
            owner_filter: None,
            state_filter: None,
            metric: Metric::Cpu,
            gpu: None,
            drive: None,
            io_sort: Sort::Disk,
            io_columns: false,
            period: 60,
            graph_open: true,
            graph_cursor: None,
            comparison: None,
            socket_pid: None,
            #[cfg(windows)]
            tcp: None,
            #[cfg(windows)]
            shortcut_active: false,
            #[cfg(windows)]
            shortcut_pending: true,
            services: Vec::new(),
            selected_service: None,
            services_busy: false,
            services_error: None,
            startups: Vec::new(),
            startup_busy: false,
            startup_error: None,
            startup_unavailable: Vec::new(),
            events: Vec::new(),
            log_id: 0,
            log_filter: None,
            log_level: None,
            log_busy: false,
            log_error: None,
            last_service_refresh: Instant::now(),
            last_log_refresh: Instant::now(),
            popup: None,
            menu_selection: None,
            menu_scroll: ScrollHandle::new(),
            modal: None,
            busy: false,
            notice: None,
            notice_id: 0,
            monitor_error: None,
        }
    }

    fn click(
        &self,
        id: impl Into<ElementId>,
        element: Div,
        cmd: Cmd,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tip = match &cmd {
            Cmd::Go(page) if self.layout.collapsed => Some(page.title()),
            Cmd::Collapse => Some(if self.layout.collapsed {
                tr::expand_sidebar()
            } else {
                tr::collapse_sidebar()
            }),
            Cmd::Refresh => Some(tr::refresh_shortcut()),
            Cmd::Pause => Some(if self.paused {
                tr::resume_shortcut()
            } else {
                tr::pause_shortcut()
            }),
            Cmd::Menu(Popup::Filters) => Some(tr::filters()),
            Cmd::Menu(Popup::ProcessView) => Some(tr::group_tooltip()),
            Cmd::ToggleBranch(_) => Some(tr::expand_shortcut()),
            Cmd::Menu(Popup::Columns) => Some(tr::visible_columns()),
            Cmd::Menu(Popup::Row(_)) => Some(tr::actions_shortcut()),
            Cmd::Sort(Sort::Network) => Some(tr::traffic_hint()),
            Cmd::Sort(Sort::Disk) => Some(tr::process_io_hint()),
            Cmd::Sort(Sort::Gpu) => Some(tr::busiest_gpu_hint()),
            Cmd::Sort(Sort::Read) => Some(tr::read_hint()),
            Cmd::Sort(Sort::Write) => Some(tr::write_hint()),
            Cmd::IoSort(Sort::Disk) => Some(tr::total_io_hint()),
            Cmd::IoProcesses => Some(tr::open_io_columns()),
            Cmd::Graph => Some(if self.graph_open {
                tr::hide_chart()
            } else {
                tr::show_chart()
            }),
            Cmd::Modal(Modal::Palette) => Some(tr::global_search()),
            Cmd::Modal(Modal::FileUsers) => Some(tr::find_file_users()),
            Cmd::Modal(Modal::Temperatures) => Some(tr::temperatures()),
            Cmd::Modal(Modal::Shortcuts) => Some(tr::shortcuts_hint()),
            Cmd::Modal(Modal::Device) => Some(tr::this_computer()),
            Cmd::Modal(Modal::Settings) => Some(tr::settings()),
            Cmd::Modal(Modal::Launch) => Some(tr::run_program()),
            Cmd::Modal(Modal::Pins) => Some(tr::pin_process()),
            Cmd::Modal(Modal::Process(_)) => Some(tr::process_details()),
            #[cfg(windows)]
            Cmd::Modal(Modal::Startup(item)) if item.missing_file => {
                Some(tr::startup_missing_file())
            }
            Cmd::Modal(Modal::Confirm(Confirm::Startup(item))) => Some(if item.enabled {
                tr::disable()
            } else {
                tr::enable()
            }),
            Cmd::Compare(Some(_)) => Some(tr::show_in_chart()),
            Cmd::NetworkGraph => Some(tr::network_graph()),
            Cmd::Export => Some(tr::export_hint()),
            Cmd::Deselect => Some(tr::deselect_shortcut()),
            _ => None,
        };
        let mut item = element.id(id).cursor_pointer().on_click(cx.listener(
            move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.act(cmd.clone(), event.position(), window, cx);
            },
        ));
        if let Some(text) = tip {
            item = item.tooltip(move |_, cx| cx.new(|_| Tip(text)).into());
        }
        item
    }
}

impl Render for Tasker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        self.layout = Layout::at(size.width.into(), size.height.into(), self.prefs.collapsed);
        self.layout.custom_frame = self.custom_frame(window);
        let body = match self.page {
            Page::Processes => self.processes(cx),
            Page::Performance => self.performance(cx),
            Page::Services => self.services_view(cx),
            Page::Network => self.network(cx),
            Page::Startup => self.startup_view(cx),
            Page::Journal => self.journal(cx),
            Page::Environments => self.environments_view(cx),
        };
        let mut main = row()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(SURFACE.rgb())
            .text_color(INK.rgb())
            .font_family(i18n::current().font_family())
            .text_size(px(13.))
            .line_height(px(20.))
            .track_focus(&self.focus)
            .on_drop::<ExternalPaths>(cx.listener(Self::drop_file))
            .on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(Self::move_thumb))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.drag = None),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.drag = None),
            )
            .child(self.sidebar(cx))
            .child(
                col()
                    .h_full()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        col()
                            .flex_1()
                            .px(px(self.layout.pad))
                            .overflow_hidden()
                            .child(self.header(window, cx))
                            .child(body),
                    )
                    .child(self.footer(cx)),
            );
        if self.layout.custom_frame {
            main = main.child(chrome::controls(window, cx));
            #[cfg(target_os = "linux")]
            {
                main = chrome::track_title_drag(main, cx);
                if !window.is_maximized() {
                    main = chrome::resize_handles(main, window);
                }
            }
        }
        if let Some((popup, at)) = self.popup {
            main = main.child(self.menu(popup, at, cx));
        }
        if let Some(modal) = self.modal.clone() {
            main = main.child(self.dialog(modal, window, cx));
        }
        if let Some((text, error, _)) = &self.notice {
            main = main.child(
                row()
                    .absolute()
                    .bottom(px(58.))
                    .left_0()
                    .right_0()
                    .justify_center()
                    .child(
                        row()
                            .py(px(10.))
                            .px(px(15.))
                            .max_w(px(self.layout.width - 48.))
                            .gap(px(10.))
                            .bg((if *error { TOAST_ERROR } else { TOAST }).rgb())
                            .rounded(px(9.))
                            .shadow_md()
                            .text_color(ON_SOLID.rgb())
                            .child(div().max_w(px(580.)).child(text.clone()))
                            .child(self.click(
                                "close-toast",
                                row().child(icon("x", 14., ON_SOLID)),
                                Cmd::Dismiss,
                                cx,
                            )),
                    ),
            );
        }
        main
    }
}

pub fn run() -> anyhow::Result<()> {
    Application::new().with_assets(Assets).run(|cx| {
        let fonts = ASSETS
            .get_dir("fonts")
            .unwrap()
            .files()
            .filter(|file| {
                i18n::current() == i18n::Language::Ja
                    || !file
                        .path()
                        .file_name()
                        .is_some_and(|name| name.to_string_lossy().starts_with("TaskerJP-"))
            })
            .map(|font| Cow::Borrowed(font.contents()))
            .collect();
        if let Err(e) = cx.text_system().add_fonts(fonts) {
            eprintln!("Tasker fonts: {e}");
        }
        let mut bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
        if let Some(display) = cx.primary_display() {
            let space = display.bounds().size;
            let w = px(1440.).min((space.width - px(64.)).max(px(760.)));
            let h = px(900.).min((space.height - px(105.)).max(px(540.)));
            bounds = Bounds::centered(None, size(w, h), cx);
        }
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(760.), px(540.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Tasker".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(15.), px(10.))),
                }),
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("org.tasker.Tasker".to_string()),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Tasker::new(window, cx)),
        )
        .unwrap_or_else(|error| panic!("{}: {error:#}", tr::window_failed()));
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                tasker::platform::shutdown();
                // GPUI's X11 and Wayland backends stop their event loop in
                // drop_window. Calling quit here re-borrows the X11 event handler.
                #[cfg(not(target_os = "linux"))]
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
    tasker::platform::shutdown();
    Ok(())
}
