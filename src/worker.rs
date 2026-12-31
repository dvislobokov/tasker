//! Only send plain data across the GPUI boundary. Blocking OS calls never run in render().
use crate::i18n::text as tr;
use crate::{data::*, monitor::Monitor, platform, prefs::Preferences};
use async_channel::{Receiver, Sender};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type Response<T> = Result<T, String>;

pub enum Update {
    Sample(Instant, Box<Sample>),
    Services(Response<Vec<Service>>),
    Startup(Response<StartupInventory>),
    Events(u64, Response<Vec<Event>>),
    #[cfg(windows)]
    TcpSession(Response<platform::TcpSession>),
    #[cfg(windows)]
    Shortcut {
        active: bool,
        result: Response<()>,
    },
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
    Container(String, crate::environments::Operation),
    #[cfg(windows)]
    EnableTcp,
    #[cfg(windows)]
    Shortcut(Option<bool>),
    FlushPreferences,
    Export(PathBuf, String),
}
enum Sampling {
    Cadence(Option<Duration>),
    Refresh,
}

// Coalesce quick changes without locking the queue during file I/O. Shutdown
// only needs to wait for an active write, never for a slow service request.
#[derive(Default)]
struct PendingPreferences {
    latest: Mutex<Option<Preferences>>,
    writer: Mutex<()>,
}

impl PendingPreferences {
    fn queue(&self, prefs: Preferences) -> bool {
        self.latest.lock().unwrap().replace(prefs).is_none()
    }

    fn flush(&self, write: impl FnOnce(&Preferences) -> anyhow::Result<()>) -> anyhow::Result<()> {
        let _writer = self.writer.lock().unwrap();
        let snapshot = self.latest.lock().unwrap().take();
        if let Some(prefs) = snapshot {
            write(&prefs)?;
        }
        Ok(())
    }
}

pub struct Workers {
    cadence: mpsc::Sender<Sampling>,
    jobs: mpsc::Sender<Action>,
    logs: mpsc::Sender<(u64, Option<Service>)>,
    preferences: Arc<PendingPreferences>,
}

impl Drop for Workers {
    fn drop(&mut self) {
        if let Err(error) = self.preferences.flush(Preferences::save) {
            eprintln!("Tasker preferences: {error:#}");
        }
    }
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
        let preferences = Arc::new(PendingPreferences::default());
        let pending = Arc::clone(&preferences);
        std::thread::spawn(move || {
            while let Ok(job) = commands.recv() {
                let event = match job {
                    Action::Services => Update::Services(fetch_services()),
                    Action::Startup => Update::Startup(fetch_startup()),
                    Action::Process(key, action) => {
                        let result = platform::process_action(key, action).map(|_| {
                            match action {
                                ProcessAction::Terminate => tr::end_requested(),
                                ProcessAction::Suspend => tr::process_suspended(),
                                ProcessAction::Resume => tr::process_resumed(),
                            }
                            .to_owned()
                        });
                        let _ = refresh.send(Sampling::Refresh);
                        Update::Done(result.map_err(message))
                    }
                    Action::Container(id, operation) => Update::Done(
                        crate::environments::operate(&id, operation)
                            .map(|_| tr::done().to_string())
                            .map_err(message),
                    ),
                    Action::Launch(path) => {
                        let result = platform::launch(&path).map(tr::launched);
                        let _ = refresh.send(Sampling::Refresh);
                        Update::Done(result.map_err(message))
                    }
                    Action::Service(name, action) => {
                        let result = platform::service_action(&name, action)
                            .map(|_| tr::service_command_sent().to_owned());
                        let _ = send.send_blocking(Update::Done(result.map_err(message)));
                        Update::Services(fetch_services())
                    }
                    Action::SetStartup(item, enabled) => {
                        let result = platform::set_startup(&item, enabled);
                        #[cfg(windows)]
                        let result = result.and_then(|_| {
                            if platform::shortcut::owns(&item) {
                                platform::shortcut::sync()?;
                            }
                            Ok(())
                        });
                        let result = result.map(|_| tr::startup_updated().to_owned());
                        let _ = send.send_blocking(Update::Done(result.map_err(message)));
                        Update::Startup(fetch_startup())
                    }
                    #[cfg(windows)]
                    Action::Shortcut(wanted) => {
                        let result = match wanted {
                            Some(on) => platform::shortcut::configure(on),
                            None => platform::shortcut::sync(),
                        };
                        Update::Shortcut {
                            active: platform::shortcut::active(),
                            result: result.map_err(message),
                        }
                    }
                    #[cfg(windows)]
                    Action::EnableTcp => {
                        Update::TcpSession(platform::TcpSession::start().map_err(message))
                    }
                    Action::FlushPreferences => match pending.flush(Preferences::save) {
                        Ok(()) => continue,
                        Err(err) => Update::Error(message(err)),
                    },
                    Action::Export(path, text) => Update::Done(
                        crate::prefs::write_atomic(&path, text.as_bytes())
                            .map(|_| tr::log_saved().into())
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
                preferences,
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
    pub fn save_preferences(&self, prefs: Preferences) {
        if self.preferences.queue(prefs) {
            self.request(Action::FlushPreferences);
        }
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
fn fetch_startup() -> Response<StartupInventory> {
    #[cfg(windows)]
    let mut list = platform::startup_inventory();
    #[cfg(not(windows))]
    let mut list = StartupInventory {
        entries: platform::startup().map_err(message)?,
        unavailable: Vec::new(),
    };
    // Windows keeps a stable alphabetical position when the switch changes.
    list.entries
        .sort_by_cached_key(|s| (!cfg!(windows) && !s.enabled, s.name.to_lowercase()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::ThemeMode;

    #[test]
    fn shutdown_flushes_the_latest_theme_even_with_an_earlier_save_pending() {
        let queue = PendingPreferences::default();
        let mut prefs = Preferences {
            theme: ThemeMode::Light,
            ..Preferences::default()
        };
        assert!(queue.queue(prefs.clone()));
        prefs.theme = ThemeMode::Dark;
        assert!(!queue.queue(prefs.clone()));
        let mut written = Vec::new();
        queue
            .flush(|current| {
                written.push(current.theme);
                // A change during file I/O needs its own flush.
                prefs.theme = ThemeMode::System;
                assert!(queue.queue(prefs.clone()));
                Ok(())
            })
            .unwrap();
        queue
            .flush(|current| {
                written.push(current.theme);
                Ok(())
            })
            .unwrap();
        assert_eq!(written, [ThemeMode::Dark, ThemeMode::System]);
        queue
            .flush(|_| panic!("a stale worker must not overwrite the last save"))
            .unwrap();
    }
}
