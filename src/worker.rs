//! Only send plain data across the GPUI boundary. Blocking OS calls never run in render().
use crate::{data::*, monitor::Monitor, platform, prefs::Preferences};
use async_channel::{Receiver, Sender};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

pub type Response<T> = Result<T, String>;

pub enum Update {
    Sample(Instant, Box<Sample>),
    Services(Response<Vec<Service>>),
    Startup(Response<Vec<Startup>>),
    Events(u64, Response<Vec<Event>>),
    Done(Response<String>),
    Error(String),
}

pub enum Action {
    Services,
    Startup,
    Process(ProcessKey, ProcessAction),
    Service(String, ServiceAction),
    SetStartup(Startup, bool),
    Launch(String),
    Save(Preferences),
    Export(PathBuf, String),
}
enum Sampling {
    Cadence(Option<Duration>),
    Refresh,
}

pub struct Workers {
    cadence: mpsc::Sender<Sampling>,
    jobs: mpsc::Sender<Action>,
    logs: mpsc::Sender<(u64, Option<Service>)>,
}
impl Workers {
    pub fn start(seconds: u64) -> (Self, Receiver<Update>) {
        let (send, events) = async_channel::bounded(8);
        let (cadence, timer) = mpsc::channel();
        let (jobs, commands) = mpsc::channel();
        let (logs, requests) = mpsc::channel::<(u64, Option<Service>)>();
        let updates = send.clone();
        std::thread::spawn(move || {
            if let Err(e) = sample_loop(timer, &updates, seconds) {
                let _ = updates.send_blocking(Update::Error(format!("{e:#}")));
            }
        });
        let updates = send.clone();
        std::thread::spawn(move || {
            while let Ok(mut request) = requests.recv() {
                // Skipping queued intermediate selections keeps keyboard navigation responsive.
                for newer in requests.try_iter() {
                    request = newer;
                }
                let (id, service) = request;
                let rows = platform::events(service.as_ref()).map_err(message);
                if updates.send_blocking(Update::Events(id, rows)).is_err() {
                    break;
                }
            }
        });
        let refresh = cadence.clone();
        std::thread::spawn(move || {
            while let Ok(job) = commands.recv() {
                let event = match job {
                    Action::Services => Update::Services(fetch_services()),
                    Action::Startup => Update::Startup(fetch_startup()),
                    Action::Process(key, action) => {
                        let result = platform::process_action(key, action).map(|_| {
                            match action {
                                ProcessAction::Terminate => "Запрос на завершение отправлен",
                                ProcessAction::Suspend => "Процесс приостановлен",
                                ProcessAction::Resume => "Процесс возобновлён",
                            }
                            .to_owned()
                        });
                        let _ = refresh.send(Sampling::Refresh);
                        Update::Done(result.map_err(message))
                    }
                    Action::Launch(path) => {
                        let result = platform::launch(&path)
                            .map(|pid| format!("Программа запущена · PID {pid}"));
                        let _ = refresh.send(Sampling::Refresh);
                        Update::Done(result.map_err(message))
                    }
                    Action::Service(name, action) => {
                        let result = platform::service_action(&name, action)
                            .map(|_| "Команда службе отправлена".to_owned());
                        let _ = send.send_blocking(Update::Done(result.map_err(message)));
                        Update::Services(fetch_services())
                    }
                    Action::SetStartup(item, enabled) => {
                        let result = platform::set_startup(&item, enabled)
                            .map(|_| "Параметры автозагрузки изменены".to_owned());
                        let _ = send.send_blocking(Update::Done(result.map_err(message)));
                        Update::Startup(fetch_startup())
                    }
                    Action::Save(prefs) => match prefs.save() {
                        Ok(()) => continue,
                        Err(err) => Update::Error(message(err)),
                    },
                    Action::Export(path, text) => Update::Done(
                        crate::prefs::write_atomic(&path, text.as_bytes())
                            .map(|_| "Журнал сохранён".into())
                            .map_err(message),
                    ),
                };
                if send.send_blocking(event).is_err() {
                    break;
                }
            }
        });
        (
            Self {
                cadence,
                jobs,
                logs,
            },
            events,
        )
    }
    pub fn set_interval(&self, seconds: u64, paused: bool) {
        let _ = self.cadence.send(Sampling::Cadence(
            (!paused).then(|| Duration::from_secs(seconds)),
        ));
    }
    pub fn refresh(&self) {
        let _ = self.cadence.send(Sampling::Refresh);
    }
    pub fn request(&self, action: Action) {
        let _ = self.jobs.send(action);
    }
    pub fn events(&self, id: u64, service: Option<Service>) {
        let _ = self.logs.send((id, service));
    }
}

fn message(err: anyhow::Error) -> String {
    format!("{err:#}")
}
fn fetch_services() -> Response<Vec<Service>> {
    let mut list = platform::services().map_err(message)?;
    list.sort_by_cached_key(|s| (s.state != ServiceState::Running, s.title.to_lowercase()));
    Ok(list)
}
fn fetch_startup() -> Response<Vec<Startup>> {
    let mut list = platform::startup().map_err(message)?;
    list.sort_by_cached_key(|s| (!s.enabled, s.name.to_lowercase()));
    Ok(list)
}

fn sample_loop(
    timer: mpsc::Receiver<Sampling>,
    updates: &Sender<Update>,
    seconds: u64,
) -> anyhow::Result<()> {
    let mut monitor = Monitor::new()?;
    let mut interval = Some(Duration::from_secs(seconds));
    let mut first = true;
    let mut next = Instant::now();
    loop {
        let signal = match interval {
            None => timer.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(_) => timer.recv_timeout(next.saturating_duration_since(Instant::now())),
        };
        match signal {
            Ok(Sampling::Cadence(value)) => {
                interval = value;
                if interval.is_none() {
                    continue;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Ok(Sampling::Refresh) | Err(RecvTimeoutError::Timeout) => {}
        }
        let now = Instant::now();
        let snapshot = monitor.sample();
        if updates
            .send_blocking(Update::Sample(now, Box::new(snapshot)))
            .is_err()
        {
            break;
        }
        let period = if first {
            Duration::from_millis(450)
        } else {
            interval.unwrap_or_default()
        };
        next = (now + period).max(Instant::now() + Duration::from_millis(100));
        first = false;
    }
    Ok(())
}
