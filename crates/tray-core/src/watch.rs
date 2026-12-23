mod error;

use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::Instant;

use drakeflake_config::{Config, TargetName};
use drakeflake_flake::Nix;

pub use self::error::WatchError;
use crate::evaluate::{Spawned, spawn};

/// Editors save in bursts.
const QUIET: Duration = Duration::from_secs(30);
const RECHECK: Duration = Duration::from_secs(60);
/// Build outputs change without the configuration changing.
const SKIPPED_FOLDERS: [&str; 2] = ["result", "target"];

#[must_use = "a watch on the old folder or with the switch off must end"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tick {
    Continue,
    Restart,
}

struct Settle {
    nix: Nix,
    target: TargetName,
    pending: Option<Instant>,
    last_recheck: Instant,
}

impl Settle {
    #[must_use = "the wait state does nothing by itself"]
    fn new(nix: Nix, target: TargetName, carried: Option<Instant>) -> Self {
        Self {
            nix,
            target,
            pending: carried,
            last_recheck: Instant::now(),
        }
    }

    #[must_use = "the time to wait for the next event"]
    fn wait(&self) -> Duration {
        self.pending
            .map_or(RECHECK, |since| QUIET.saturating_sub(since.elapsed()))
    }

    fn changed(&mut self) {
        self.pending = Some(Instant::now());
    }

    #[must_use = "a waiting change is lost unless the next watch carries it"]
    const fn pending(&self) -> Option<Instant> {
        self.pending
    }

    fn tick(&mut self, folder: &Path) -> Tick {
        if self.pending.is_some_and(|since| since.elapsed() >= QUIET) {
            self.pending = evaluate(&self.nix, &self.target);
        }

        if self.last_recheck.elapsed() < RECHECK {
            return Tick::Continue;
        }

        self.last_recheck = Instant::now();

        if watched_folder(&settings(), &self.target).as_deref() == Some(folder) {
            Tick::Continue
        } else {
            drakeflake_log::info!("the flake watch settings changed, restarting the watch");
            Tick::Restart
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Quiet,
    Changed,
    RootGone,
}

pub trait Source {
    fn wait(&mut self, timeout: Duration) -> Result<Event, WatchError>;
}

#[must_use = "only reads the settings"]
fn settings() -> Config {
    drakeflake_config::load().config
}

#[must_use = "only reads the settings"]
fn watched_folder(config: &Config, name: &TargetName) -> Option<PathBuf> {
    let target = config.targets.find(name.as_str())?;

    drakeflake_flake::local_flake_dir(&target.nix.flake_path)
        .filter(|_| target.tray && config.tray.watch_flake)
}

/// The targets to watch that no thread watches yet.
#[must_use = "only names the targets"]
fn unwatched(config: &Config, watching: &BTreeMap<String, JoinHandle<()>>) -> Vec<TargetName> {
    config
        .targets
        .iter()
        .map(|target| &target.name)
        .filter(|name| !watching.contains_key(name.as_str()))
        .filter(|name| watched_folder(config, name).is_some())
        .cloned()
        .collect()
}

#[must_use = "only compares the name"]
pub fn is_skipped(name: &OsStr) -> bool {
    name.as_bytes().starts_with(b".") || SKIPPED_FOLDERS.iter().any(|skipped| name == *skipped)
}

/// A tray without the watch still checks on its schedule, so a failed start is only logged.
pub fn start<S>(nix: &Nix, open: impl Fn(&Path) -> Result<S, WatchError> + Copy + Send + 'static)
where
    S: Source,
{
    let nix = nix.clone();

    spawn_watch("watch".to_owned(), move || run(&nix, open));
}

fn spawn_watch(name: String, body: impl FnOnce() + Send + 'static) -> Option<JoinHandle<()>> {
    std::thread::Builder::new()
        .name(name)
        .spawn(body)
        .inspect_err(|error| drakeflake_log::warn!("cannot start the flake watch: {error}"))
        .ok()
}

/// One thread per watched target, because a source waits on one folder.
fn run<S>(nix: &Nix, open: impl Fn(&Path) -> Result<S, WatchError> + Copy + Send + 'static) -> !
where
    S: Source,
{
    let mut watching = BTreeMap::new();

    loop {
        watching.retain(|_, thread: &mut JoinHandle<()>| !thread.is_finished());

        for name in unwatched(&settings(), &watching) {
            let (nix, target) = (nix.clone(), name.clone());

            if let Some(thread) = spawn_watch(format!("watch {name}"), move || {
                run_one(&nix, &target, open);
            }) {
                watching.insert(name.to_string(), thread);
            }
        }

        std::thread::sleep(RECHECK);
    }
}

/// Ends when the target is removed or its watch is switched off.
fn run_one<S>(nix: &Nix, target: &TargetName, open: impl Fn(&Path) -> Result<S, WatchError>)
where
    S: Source,
{
    let mut carried = None;

    while let Some(folder) = watched_folder(&settings(), target) {
        drakeflake_log::info!("watching {} for changes", folder.display());

        let mut settle = Settle::new(nix.clone(), target.clone(), carried);
        let ended = watch(&mut settle, &folder, &open);
        carried = settle.pending();

        if let Err(error) = ended {
            drakeflake_log::warn!("flake watch stopped: {error}");
            std::thread::sleep(RECHECK);
        }
    }
}

fn watch<S>(
    settle: &mut Settle,
    folder: &Path,
    open: &impl Fn(&Path) -> Result<S, WatchError>,
) -> Result<(), WatchError>
where
    S: Source,
{
    let mut source = open(folder)?;

    loop {
        match source.wait(settle.wait())? {
            Event::Quiet => {}
            Event::Changed => settle.changed(),
            Event::RootGone => {
                drakeflake_log::info!("the flake folder was moved or removed");
                settle.changed();
                return Ok(());
            }
        }

        if settle.tick(folder) == Tick::Restart {
            return Ok(());
        }
    }
}

/// A start that did not happen restarts the quiet time, so the change is not lost.
fn evaluate(nix: &Nix, name: &TargetName) -> Option<Instant> {
    let config = settings();
    let target = config.targets.find(name.as_str())?;

    match spawn(nix.clone(), target.nix.clone(), config.layout.mode) {
        Spawned::Started => {
            drakeflake_log::info!("flake files changed, starting the background evaluation");
            None
        }
        Spawned::AlreadyRunning | Spawned::Failed => Some(Instant::now()),
    }
}

#[cfg(test)]
mod tests;
