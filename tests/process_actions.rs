//! Only the disposable subprocess spawned below is ever targeted by the test.
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tasker::{
    data::{ProcessAction::*, ProcessKey},
    monitor::Monitor,
    platform,
};

struct Fixture(Child);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "only run inside a child process owned by the integration test"]
fn waiting_fixture() {
    std::thread::sleep(Duration::from_secs(30));
}

fn spawn_fixture() -> anyhow::Result<Fixture> {
    Ok(Fixture(
        Command::new(std::env::current_exe()?)
            .args(["--ignored", "--exact", "waiting_fixture"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    ))
}

#[test]
fn verify_identity_suspend_resume_and_terminate_only_our_child() -> anyhow::Result<()> {
    let mut child = spawn_fixture()?;
    let mut monitor = Monitor::new()?;
    let pid = child.0.id();
    let snapshot = monitor.sample();
    let key = snapshot.by_pid(pid).expect("fixture process missing").key;
    assert!(!snapshot.process(key).unwrap().protected);
    let details = tasker::inspect::details(key)?;
    assert!(details.started > 0);
    if let Some(command) = details.command {
        assert!(command.contains("waiting_fixture"));
    }
    let stale = ProcessKey {
        started: key.started + 1,
        ..key
    };
    assert!(platform::process_action(stale, Suspend).is_err());
    platform::process_action(key, Suspend)?;
    std::thread::sleep(Duration::from_millis(100));
    assert!(monitor.sample().process(key).unwrap().paused);
    platform::process_action(key, Resume)?;
    std::thread::sleep(Duration::from_millis(100));
    assert!(!monitor.sample().process(key).unwrap().paused);
    assert!(child.0.try_wait()?.is_none());
    platform::process_action(key, Terminate)?;
    let start = Instant::now();
    while child.0.try_wait()?.is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "fixture did not exit"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // The shutdown flag lives for the lifetime of this test binary.
    let mut held = spawn_fixture()?;
    let key = monitor.sample().by_pid(held.0.id()).unwrap().key;
    platform::process_action(key, Suspend)?;
    platform::shutdown();
    assert!(platform::process_action(key, Suspend).is_err());
    std::thread::sleep(Duration::from_millis(100));
    assert!(!monitor.sample().process(key).unwrap().paused);
    assert!(held.0.try_wait()?.is_none());
    Ok(())
}
