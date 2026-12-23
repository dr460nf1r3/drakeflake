use core::sync::atomic::{AtomicBool, Ordering};

use drakeflake_config::{LayoutMode, Nix as Saved};
use drakeflake_evaluate::{Cache, Refreshed};
use drakeflake_flake::{
    FlakeError, Nix, Target, choose_host, list_hosts, local_hostname, normalize_flake,
};

use crate::error::EvaluationError;

static RUNNING: AtomicBool = AtomicBool::new(false);

#[must_use = "a change is lost unless a start that did not happen is tried again"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spawned {
    Started,
    AlreadyRunning,
    Failed,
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

            if let Err(error) = run(&nix, &saved, layout) {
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

fn run(nix: &Nix, saved: &Saved, layout: LayoutMode) -> Result<(), EvaluationError> {
    let target = resolve_target(nix, saved)?;
    let content_hash = drakeflake_flake::content_hash(nix, &target)?;
    let fingerprint = drakeflake_flake::fingerprint_from(nix, &target, &content_hash)?;

    if Cache::for_target(&target).is_current(Some(fingerprint.as_str())) {
        drakeflake_log::info!("the flake is unchanged since the last evaluation");
        return Ok(());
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
            Ok(())
        }
        Refreshed::Busy => {
            drakeflake_log::info!("another evaluation of this flake is running, skipping");
            Ok(())
        }
        Refreshed::Incomplete => Err(EvaluationError::Incomplete),
    }
}

pub fn resolve_target(nix: &Nix, saved: &Saved) -> Result<Target, FlakeError> {
    let flake = normalize_flake(&saved.flake_path);
    let hosts = list_hosts(nix, &flake)?;
    let local = local_hostname(nix.context());
    let host = choose_host(
        &hosts,
        saved.host.as_ref().map(AsRef::<str>::as_ref),
        local.as_deref(),
    )?;

    Ok(Target {
        flake,
        host: host.name,
        kind: host.kind,
    })
}
