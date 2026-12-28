//! Saved settings that do not run yet. On disk, since a restart of the app applies nothing.

mod built;

use std::path::PathBuf;

use built::{Built, Machine};
use drakeflake_flake::{Nix, SystemKind, Target};
use drakeflake_render::HostName;
use drakeflake_state::ManagedState;
use serde::{Deserialize, Serialize};

use super::checkup::CheckupMsg;
use super::operations::{Exclusive, Outcome};
use super::preview::is_this_machine;
use super::services::Services;
use super::{CacheRoot, Mode, SystemMsg, generations, impact, state_file};

const FILE: &str = "unapplied.json";

/// How the last try to apply them ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Attempt {
    None,
    Failed,
    Cancelled,
    /// Built, and the default of the next start.
    NextBoot,
    /// They run, but the next start brings back an older system.
    UntilReboot,
    /// They ran before an older generation came back.
    OlderRuns,
    /// They ran, and no generation has them.
    Gone,
}

impl Attempt {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "saved",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::NextBoot => "next-boot",
            Self::UntilReboot => "until-reboot",
            Self::OlderRuns => "older-runs",
            Self::Gone => "gone",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unapplied {
    pub attempt: Attempt,
    /// What the last try was asked to do, while nothing came of it.
    pub tried: Option<Mode>,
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
    #[serde(default)]
    tried: Option<Mode>,
    /// Set once a rebuild worked. The system then decides, not the attempt.
    #[serde(default)]
    built: Option<Built>,
    /// The build of `applied`, while other settings are saved.
    #[serde(default)]
    replaced: Option<Built>,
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
        let (applied, own) = kept
            .as_ref()
            .map_or((before, false), |entry| (entry.applied.clone(), entry.own));

        let own = own || changes_own;
        let built = kept
            .as_ref()
            .and_then(|entry| entry.built.clone().or_else(|| entry.replaced.clone()));

        if !own && applied == *now {
            return kept.filter(|_| built.is_some()).map(|entry| Self {
                built,
                replaced: None,
                ..entry
            });
        }

        Some(Self {
            flake: target.flake.clone(),
            host: target.host.clone(),
            running: running(target.kind),
            applied,
            own,
            attempt: Attempt::None,
            tried: None,
            built: None,
            replaced: built,
        })
    }
}

struct UnappliedFile(PathBuf);

impl UnappliedFile {
    fn for_hub(caches: &CacheRoot) -> Option<Self> {
        state_file::locate(caches, FILE).map(Self)
    }

    fn read(&self) -> Vec<Entry> {
        state_file::read(&self.0)
    }

    fn entry(&self, target: &Target) -> Option<Entry> {
        self.state(target).map(|(entry, _)| entry)
    }

    fn state(&self, target: &Target) -> Option<(Entry, Attempt)> {
        let entry = self.read().into_iter().find(|entry| entry.is_of(target))?;

        let attempt = match &entry.built {
            Some(built) => built.state(&Machine::read(target.kind))?,
            None if entry.running == running(target.kind) => entry.attempt,
            None => return None,
        };

        Some((entry, attempt))
    }

    fn set(&self, target: &Target, entry: Option<Entry>) {
        let before = self.read();
        let mut entries = before.clone();
        entries.retain(|kept| !kept.is_of(target));
        entries.extend(entry);

        if entries != before {
            state_file::write(&self.0, &entries);
        }
    }
}

fn running(kind: SystemKind) -> Option<PathBuf> {
    match kind {
        SystemKind::Home => generations::running(kind),
        SystemKind::NixOs | SystemKind::Darwin => impact::running_system(),
    }
}

pub(super) fn is_here(nix: &Nix, target: &Target) -> bool {
    match target.kind {
        SystemKind::Home => is_this_machine(nix, target),
        SystemKind::NixOs | SystemKind::Darwin => impact::is_here(nix, target),
    }
}

#[must_use = "only reads what is remembered"]
pub(super) fn read(services: Services<'_>, target: &Target) -> Option<Unapplied> {
    UnappliedFile::for_hub(services.caches)
        .and_then(|file| file.state(target))
        .map(|(entry, attempt)| Unapplied {
            attempt,
            tried: entry.tried.filter(|_| entry.built.is_none()),
        })
}

fn post(services: Services<'_>, target: &Target) {
    services
        .mail
        .system
        .post(SystemMsg::Unapplied(read(services, target)));
}

/// After a change of the running generation.
pub(super) fn post_selected(run: &Exclusive) {
    if let Some(target) = run.session().target() {
        post(run.hub().services(), &target);
    }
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
        let last = file.read().into_iter().find(|entry| entry.is_of(target));

        // A switch can fail after it changed the running system.
        let tried = |attempt| {
            last.map(|entry| Entry {
                attempt,
                tried: Some(mode),
                running: running(target.kind),
                ..entry
            })
        };

        let entry = match outcome {
            Outcome::Succeeded => applied(run, target, mode),
            Outcome::Failed => tried(Attempt::Failed),
            Outcome::Cancelled => tried(Attempt::Cancelled),
        };

        file.set(target, entry);
    }

    if outcome.is_success() {
        services.mail.checkup.post(CheckupMsg::Activated);
    }

    post(services, target);
}

/// What is saved is built now, but it runs or starts only as `mode` says.
fn applied(run: &Exclusive, target: &Target, mode: Mode) -> Option<Entry> {
    if !is_here(run.nix(), target) {
        return None;
    }

    let machine = Machine::read(target.kind);
    let built = machine.built(mode)?;
    let path = run.session().managed_file().ok()?;

    Some(Entry {
        flake: target.flake.clone(),
        host: target.host.clone(),
        applied: run.session().load_managed(&path).ok()?,
        running: running(target.kind),
        own: false,
        attempt: Attempt::None,
        tried: None,
        built: Some(built),
        replaced: None,
    })
}

#[cfg(test)]
mod tests;
