//! Saved settings that do not run yet. On disk, since a restart of the app applies nothing.

use std::path::PathBuf;

use drakeflake_flake::{Nix, SystemKind, Target};
use drakeflake_render::HostName;
use drakeflake_state::ManagedState;
use serde::{Deserialize, Serialize};

use super::operations::{Exclusive, Outcome};
use super::preview::is_this_machine;
use super::services::Services;
use super::{CacheRoot, Mode, SystemMsg, generations, impact};

const FILE: &str = "unapplied.json";

/// How the last try to apply them ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Attempt {
    None,
    Failed,
    Cancelled,
}

impl Attempt {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "saved",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    flake: String,
    host: HostName,
    /// A rebuild outside of the app changes it, which ends the entry.
    running: Option<PathBuf>,
    /// The settings that the running system was made from.
    applied: ManagedState,
    /// Files of the user changed as well, which no later save of the settings takes back.
    own: bool,
    attempt: Attempt,
}

impl Entry {
    fn is_of(&self, target: &Target) -> bool {
        self.flake == target.flake && self.host == target.host
    }

    fn after_save(
        kept: Option<Self>,
        target: &Target,
        before: ManagedState,
        now: &ManagedState,
        changes_own: bool,
    ) -> Option<Self> {
        let (applied, own) = kept.map_or((before, false), |entry| (entry.applied, entry.own));
        let own = own || changes_own;

        (own || applied != *now).then(|| Self {
            flake: target.flake.clone(),
            host: target.host.clone(),
            running: running(target.kind),
            applied,
            own,
            attempt: Attempt::None,
        })
    }
}

struct UnappliedFile(PathBuf);

impl UnappliedFile {
    #[cfg(not(test))]
    fn for_hub(_caches: &CacheRoot) -> Option<Self> {
        drakeflake_fs::state_dir()
            .inspect_err(|error| log::warn!("no state dir for unapplied settings: {error}"))
            .ok()
            .map(|dir| Self(dir.join(FILE)))
    }

    #[cfg(test)]
    fn for_hub(caches: &CacheRoot) -> Option<Self> {
        Some(Self(caches.path()?.join(FILE)))
    }

    fn read(&self) -> Vec<Entry> {
        std::fs::read_to_string(&self.0)
            .ok()
            .and_then(|text| {
                serde_json::from_str(&text)
                    .inspect_err(|error| log::warn!("{} is ignored: {error}", self.0.display()))
                    .ok()
            })
            .unwrap_or_default()
    }

    fn entry(&self, target: &Target) -> Option<Entry> {
        self.read()
            .into_iter()
            .find(|entry| entry.is_of(target) && entry.running == running(target.kind))
    }

    fn set(&self, target: &Target, entry: Option<Entry>) {
        let before = self.read();
        let mut entries = before.clone();
        entries.retain(|kept| !kept.is_of(target));
        entries.extend(entry);

        if entries == before {
            return;
        }

        let written = serde_json::to_string(&entries)
            .map_err(std::io::Error::from)
            .and_then(|text| drakeflake_fs::atomic_write(&self.0, &text));

        if let Err(error) = written {
            log::warn!("cannot remember what is not applied: {error}");
        }
    }
}

fn running(kind: SystemKind) -> Option<PathBuf> {
    match kind {
        SystemKind::Home => generations::running(kind),
        SystemKind::NixOs | SystemKind::Darwin => impact::running_system(),
    }
}

fn is_here(nix: &Nix, target: &Target) -> bool {
    match target.kind {
        SystemKind::Home => is_this_machine(nix, target),
        SystemKind::NixOs | SystemKind::Darwin => impact::is_here(nix, target),
    }
}

#[must_use = "only reads what is remembered"]
pub(super) fn attempt(services: Services<'_>, target: &Target) -> Option<Attempt> {
    UnappliedFile::for_hub(services.caches)
        .and_then(|file| file.entry(target))
        .map(|entry| entry.attempt)
}

fn post(services: Services<'_>, target: &Target) {
    services
        .mail
        .system
        .post(SystemMsg::Unapplied(attempt(services, target)));
}

/// Another machine applies its settings on its own, so nothing here would ever end its entry.
pub(super) fn saved(
    run: &Exclusive,
    target: &Target,
    before: ManagedState,
    now: &ManagedState,
    changes_own: bool,
) {
    let services = run.hub().services();

    if let Some(file) = UnappliedFile::for_hub(services.caches)
        && is_here(run.nix(), target)
    {
        let kept = file.entry(target);
        file.set(
            target,
            Entry::after_save(kept, target, before, now, changes_own),
        );
    }

    post(services, target);
}

pub(super) fn ended(run: &Exclusive, target: &Target, mode: Mode, outcome: Outcome) {
    if !mode.needs_root() {
        return;
    }

    let services = run.hub().services();

    if let Some(file) = UnappliedFile::for_hub(services.caches) {
        let attempt = match outcome {
            Outcome::Succeeded => None,
            Outcome::Failed => Some(Attempt::Failed),
            Outcome::Cancelled => Some(Attempt::Cancelled),
        };

        let entry = attempt.and_then(|attempt| {
            // A switch can fail after it changed the running system.
            file.read()
                .into_iter()
                .find(|entry| entry.is_of(target))
                .map(|entry| Entry {
                    attempt,
                    running: running(target.kind),
                    ..entry
                })
        });

        file.set(target, entry);
    }

    post(services, target);
}

#[cfg(test)]
mod tests;
