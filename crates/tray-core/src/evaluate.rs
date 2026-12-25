use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;

use drakeflake_config::{LayoutMode, Nix as Saved};
use drakeflake_evaluate::{Cache, Refreshed};
use drakeflake_flake::{
    FlakeError, Nix, SystemKind, Target, find_host, list_hosts, normalize_flake,
};

use crate::error::EvaluationError;

/// How long to leave another evaluation of the same flake alone.
const BUSY_PAUSE: Duration = Duration::from_secs(30);

static RUNNING: AtomicBool = AtomicBool::new(false);

#[must_use = "a change is lost unless a start that did not happen is tried again"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spawned {
    Started,
    AlreadyRunning,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Attempt {
    Done,
    Busy,
}

struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

pub fn spawn(nix: Nix, saved: Saved, layout: LayoutMode) -> Spawned {
    if RUNNING
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        drakeflake_log::debug!("a background evaluation is already running");
        return Spawned::AlreadyRunning;
    }

    // Cleared on every exit, a panic or a failed spawn included.
    let running = Running;
    let started = std::thread::Builder::new()
        .name("evaluate".to_owned())
        .spawn(move || {
            let _running = running;
            lower_priority();

            if let Err(error) = until_done(BUSY_PAUSE, || run(&nix, &saved, layout)) {
                drakeflake_log::warn!("background evaluation failed: {error}");
            }
        });

    match started {
        Ok(_) => Spawned::Started,
        Err(error) => {
            drakeflake_log::warn!("cannot start the background evaluation: {error}");
            Spawned::Failed
        }
    }
}

/// Linux niceness is per thread, so only the evaluation and the `nix` it starts are slowed.
#[cfg(target_os = "linux")]
pub fn lower_priority() {
    const LOWEST_PRIORITY: i32 = 19;

    let thread = rustix::thread::gettid();

    if let Err(error) = rustix::process::setpriority_process(Some(thread), LOWEST_PRIORITY) {
        drakeflake_log::debug!("cannot lower the evaluation priority: {error}");
    }
}

/// Elsewhere niceness is per process and cannot be raised again, so the tray keeps its priority.
#[cfg(not(target_os = "linux"))]
pub const fn lower_priority() {}

/// The other evaluation may have read the files before the change that started this one.
fn until_done(
    pause: Duration,
    mut attempt: impl FnMut() -> Result<Attempt, EvaluationError>,
) -> Result<(), EvaluationError> {
    while attempt()? == Attempt::Busy {
        std::thread::sleep(pause);
    }

    Ok(())
}

fn run(nix: &Nix, saved: &Saved, layout: LayoutMode) -> Result<Attempt, EvaluationError> {
    let target = resolve_target(nix, saved)?;
    let content_hash = drakeflake_flake::content_hash(nix, &target)?;
    let fingerprint = drakeflake_flake::fingerprint_from(nix, &target, &content_hash)?;

    if Cache::for_target(&target).is_current(Some(fingerprint.as_str())) {
        drakeflake_log::info!("the flake is unchanged since the last evaluation");
        return Ok(Attempt::Done);
    }

    drakeflake_log::info!(
        "the flake changed, evaluating {}#{}",
        target.flake,
        target.host
    );

    let generated =
        drakeflake_evaluate::generated_paths(&target.flake, saved.managed_path.as_deref(), layout);

    let index_key =
        drakeflake_flake::option_index_key(nix, &target, &generated, Some(&content_hash));

    let progress = |line: &str| drakeflake_log::debug!("{line}");

    match drakeflake_evaluate::refresh(nix, &target, &fingerprint, index_key.as_deref(), &progress)
    {
        Refreshed::Complete => {
            drakeflake_log::info!("background evaluation finished");
            Ok(Attempt::Done)
        }
        Refreshed::Busy => {
            drakeflake_log::info!("another evaluation of this flake is running, waiting for it");
            Ok(Attempt::Busy)
        }
        Refreshed::Incomplete => Err(EvaluationError::Incomplete),
    }
}

pub fn resolve_target(nix: &Nix, saved: &Saved) -> Result<Target, FlakeError> {
    let flake = normalize_flake(&saved.flake_path);
    let hosts = list_hosts(nix, &flake)?.hosts;
    let host = find_host(
        nix.context(),
        &hosts,
        saved.host.as_ref().map(AsRef::<str>::as_ref),
        saved.kind.as_deref().and_then(SystemKind::from_name),
    )?;

    Ok(Target {
        flake,
        host: host.name,
        kind: host.kind,
    })
}

#[cfg(test)]
mod tests;
