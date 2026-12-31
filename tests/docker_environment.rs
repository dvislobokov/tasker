//! Opt-in end-to-end check against a local Docker Engine and a cached Linux
//! image with /bin/sleep. Only the container created here is ever targeted.
use anyhow::{Context, Result, ensure};
use std::process::Command;
use tasker::environments::{Backend, Environment, Operation, details, list, operate};

struct Fixture(String);

impl Fixture {
    fn create() -> Result<Self> {
        let image = std::env::var("TASKER_TEST_DOCKER_IMAGE")?;
        ensure!(!image.is_empty() && !image.starts_with('-'));
        let result = Command::new("docker")
            .args([
                "container",
                "create",
                "--pull=never",
                "--network=none",
                "--read-only",
                "--stop-timeout=1",
                "--entrypoint=/bin/sleep",
                &image,
                "120",
            ])
            .output()?;
        ensure!(result.status.success(), "could not create test container");
        let id = String::from_utf8(result.stdout)?.trim().to_owned();
        ensure!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()));
        Ok(Self(id))
    }

    fn snapshot(&self) -> Result<Environment> {
        list(Backend::Docker)?
            .entries
            .into_iter()
            .find(|e| e.id == self.0)
            .context("missing test container")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["container", "rm", "--force", &self.0])
            .output();
    }
}

#[test]
#[ignore = "requires a local Docker Engine and TASKER_TEST_DOCKER_IMAGE"]
fn manage_only_the_disposable_container() -> Result<()> {
    let fixture = Fixture::create()?;
    assert!(!fixture.snapshot()?.running());
    operate(&fixture.0, Operation::Start)?;
    let running = fixture.snapshot()?;
    assert!(running.running());
    assert!(running.cpu.is_some() && running.memory.is_some());
    let info = details(&running)?;
    assert!(info.processes.iter().any(|p| p.name == "sleep"));
    operate(&fixture.0, Operation::Restart)?;
    assert!(fixture.snapshot()?.running());
    operate(&fixture.0, Operation::Stop)?;
    assert!(!fixture.snapshot()?.running());
    Ok(())
}
