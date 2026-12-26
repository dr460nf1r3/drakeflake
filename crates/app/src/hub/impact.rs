//! What the staged changes would do to this machine, from a build that is never activated.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::Upcoming;
use drakeflake_file::ManagedStateExt as _;
use drakeflake_flake::{
    FlakeError, Nix, SystemKind, SystemSource, Target, dry_build, staged_system,
};
use drakeflake_fleet::{Space, StorePath};
use drakeflake_impact::{Impact, RUN, Systems};
use drakeflake_render::OptionName;
use drakeflake_state::{InputMode, ManagedState};
use drakeflake_validate::has_relative_path;
use serde_json::{Map, Value};

use super::argv::echo;
use super::cleanup::space_at;
use super::dependencies::{DependenciesMsg, read_staged};
use super::images::build_args;
use super::operations::{Exclusive, Logged, Operation, Outcome};
use super::preview::is_this_machine;
use super::programs::NIX_STORE;
use super::setup::relative_to;
use super::{ChangesMsg, Hub, HubError, Mode, generations};

/// Stands for `/run` in the self-test, whose fixture is no system of this machine.
const RUN_ROOT: &str = "DRAKEFLAKE_RUN_ROOT";
const BOOT: &str = "/boot";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Evaluate,
    Build,
    Compare,
}

#[derive(Debug)]
pub enum ImpactMsg {
    /// Whether the selected host is this machine. Another one has no running system here.
    Here(bool),
    At(Step),
    Ended(Ending),
    /// What runs after an operation, which may have switched to another system.
    Runs(Option<PathBuf>),
}

#[derive(Debug)]
pub enum Ending {
    Compared(Box<Report>),
    /// The downloads do not fit into the store, so nothing was built.
    NoRoom(Space),
    Stopped(Outcome),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub impact: Impact,
    pub settings: Vec<SettingChange>,
}

/// A staged option with what the configuration gives for it. `None` when that is not known.
#[derive(Debug, PartialEq, Eq)]
pub struct SettingChange {
    pub name: OptionName,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

struct Staged<'a> {
    kind: SystemKind,
    dir: &'a Path,
    names: Vec<OptionName>,
    before: Map<String, Value>,
}

impl From<Logged> for Ending {
    fn from(logged: Logged) -> Self {
        Self::Stopped(logged.into())
    }
}

impl Ending {
    const fn outcome(&self) -> Outcome {
        match self {
            Self::Compared(_) => Outcome::Succeeded,
            Self::NoRoom(_) => Outcome::Failed,
            Self::Stopped(outcome) => *outcome,
        }
    }
}

impl Exclusive {
    fn check_impact(&self, target: &Target, dir: &Path, plan: &ManagedState) -> Ending {
        let saved = match self.saved_state() {
            Ok(saved) => saved,
            Err(logged) => return logged.into(),
        };

        self.at(Step::Evaluate);
        let names = changed_options(&saved, plan);
        let staged = Staged {
            kind: target.kind,
            dir,
            before: self.values(SystemSource::Flake(target), &names),
            names,
        };

        if saved == *plan {
            return self.build_and_compare(&staged, SystemSource::Flake(target));
        }

        if saves_first(plan) {
            let mut ending = None;
            let outcome = self.save_and_rebuild(plan, Mode::Build, |run, _| {
                let found = run.build_and_compare(&staged, SystemSource::Flake(target));
                ending.insert(found).outcome()
            });

            return ending.unwrap_or(Ending::Stopped(outcome));
        }

        match self.write_staged(target, dir, plan) {
            Ok(file) => self.build_and_compare(&staged, SystemSource::File { file: &file, dir }),
            Err(logged) => logged.into(),
        }
    }

    fn saved_state(&self) -> Result<ManagedState, Logged> {
        let entry = self.logged(self.session().managed_file())?;
        self.logged(self.session().load_managed(&entry))
    }

    /// The file with the system that has `plan` in place of the generated files of the flake.
    fn write_staged(
        &self,
        target: &Target,
        dir: &Path,
        plan: &ManagedState,
    ) -> Result<PathBuf, Logged> {
        let (entry, _) = self.prepare_plan(target, plan, Mode::Build).ok_or(Logged)?;
        let entry = relative_to(&entry, dir).ok_or(Logged)?;
        let settings = plan.render().map_err(|errors| {
            for error in errors {
                self.console().error(error.to_string());
            }

            Logged
        })?;

        let work = self.work_folder()?;
        let settings_file = work.join("settings.nix");
        let system_file = work.join("system.nix");
        let system = self.logged(staged_system(target, &settings_file, &module_paths(&entry)))?;

        self.logged(drakeflake_fs::atomic_write(&settings_file, &settings))?;
        self.logged(drakeflake_fs::atomic_write(&system_file, &system))?;
        Ok(system_file)
    }

    fn work_folder(&self) -> Result<PathBuf, Logged> {
        let folder = self.logged(drakeflake_fs::cache_dir())?.join("impact");

        self.logged(std::fs::create_dir_all(&folder))?;
        Ok(folder)
    }

    fn build_and_compare(&self, staged: &Staged<'_>, source: SystemSource<'_>) -> Ending {
        self.compared(staged, source)
            .unwrap_or_else(|ending| ending)
    }

    fn compared(&self, staged: &Staged<'_>, source: SystemSource<'_>) -> Result<Ending, Ending> {
        let derivation = self.evaluated(source.derivation(self.nix()))?;
        let answer = self.evaluated(dry_build(self.nix(), &derivation))?;

        if let Some(space) = missing_space(&answer) {
            return Ok(Ending::NoRoom(space));
        }

        self.at(Step::Build);
        let link = self.work_folder()?.join("system");
        let args = build_args(&format!("{derivation}^out"), &link);
        self.console().log(echo(OsStr::new("nix"), &args));

        let built = self.stream_pty(OsStr::new("nix"), &args, staged.dir);
        if !built.is_success() {
            return Err(Ending::Stopped(built));
        }

        self.at(Step::Compare);
        let system = self.logged(link.canonicalize())?;

        let impact = self
            .compare_with_running(staged.kind, &system)
            .ok_or_else(|| {
                self.console()
                    .error("The new system cannot be compared with the running one.");
                Ending::Stopped(self.stopped_early())
            })?;

        let closure = (!impact.same).then(|| read_staged(self.nix(), &system));

        self.mail()
            .dependencies
            .post(DependenciesMsg::Staged(closure.flatten()));

        // It would keep the system from the garbage collector.
        if let Err(error) = std::fs::remove_file(&link) {
            log::warn!("cannot remove {}: {error}", link.display());
        }

        let mut after = self.values(source, &staged.names);
        let mut before = staged.before.clone();

        let settings = staged
            .names
            .iter()
            .map(|name| SettingChange {
                name: name.clone(),
                before: before.remove(name.as_str()),
                after: after.remove(name.as_str()),
            })
            .collect();

        Ok(Ending::Compared(Box::new(Report { impact, settings })))
    }

    /// `None` when there is no running system or Nix does not know one of the two.
    pub(super) fn compare_with_running(&self, kind: SystemKind, built: &Path) -> Option<Impact> {
        let run = run_folder();

        let running = match kind {
            SystemKind::NixOs | SystemKind::Darwin => running_system()?,
            SystemKind::Home => generations::running(kind)?,
        };

        let path = |system: &Path| system.to_str()?.parse::<StorePath>().ok();

        Impact::of(
            self.nix().context(),
            Systems {
                running: &path(&running)?,
                built: &path(built)?,
                run: &run,
            },
            space_at(BOOT).map(|space| space.free),
        )
    }

    /// Without the values the rest of the check still holds.
    fn values(&self, source: SystemSource<'_>, names: &[OptionName]) -> Map<String, Value> {
        if names.is_empty() {
            return Map::new();
        }

        source
            .values(self.nix(), names)
            .inspect_err(|error| {
                log::log!(
                    error.log_level(),
                    "no values for the impact of the changes: {error}"
                );
            })
            .unwrap_or_default()
    }

    fn evaluated<T>(&self, result: Result<T, FlakeError>) -> Result<T, Ending> {
        result.map_err(|error| {
            if error.is_cancelled() {
                return Ending::Stopped(Outcome::Cancelled);
            }

            self.console().error(error.to_string());
            self.note_failed_nix(error.output().unwrap_or_default());
            Ending::Stopped(Outcome::Failed)
        })
    }

    fn logged<T>(&self, result: Result<T, impl core::fmt::Display>) -> Result<T, Logged> {
        result.map_err(|error| {
            self.console().error(error.to_string());
            Logged
        })
    }

    fn at(&self, step: Step) {
        self.mail()
            .changes
            .post(ChangesMsg::Impact(ImpactMsg::At(step)));
    }
}

pub fn start(hub: &Arc<Hub>, plan: ManagedState) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;

    hub.spawn_exclusive(Operation::Impact, move |run| {
        let ending = run.check_impact(&target, &dir, &plan);
        let outcome = ending.outcome();

        run.mail()
            .changes
            .post(ChangesMsg::Impact(ImpactMsg::Ended(ending)));
        outcome
    })
}

/// A copy of the settings stands outside of the flake, where a path next to them leads nowhere.
pub fn saves_first(plan: &ManagedState) -> bool {
    let has_path = |state: &ManagedState| {
        state
            .options
            .values()
            .any(|option| option.mode == InputMode::Expression && has_relative_path(&option.input))
    };

    let has_patches = plan
        .customised
        .values()
        .any(|custom| !custom.patches.is_empty());

    has_patches
        || !plan.modules.is_empty()
        || has_path(plan)
        || plan.specialisations.values().any(has_path)
}

pub(super) fn is_here(nix: &Nix, target: &Target) -> bool {
    target.kind != SystemKind::Home
        && (std::env::var_os(RUN_ROOT).is_some() || is_this_machine(nix, target))
}

pub(super) fn running_system() -> Option<PathBuf> {
    run_folder().join("current-system").canonicalize().ok()
}

fn run_folder() -> PathBuf {
    std::env::var_os(RUN_ROOT).map_or_else(|| PathBuf::from(RUN), PathBuf::from)
}

pub(super) fn changed_options(saved: &ManagedState, plan: &ManagedState) -> Vec<OptionName> {
    let mut names: Vec<OptionName> = saved
        .options
        .keys()
        .chain(plan.options.keys())
        .filter(|name| saved.options.get(*name) != plan.options.get(*name))
        .cloned()
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

/// What an import can name for the entry: a `default.nix` also answers to its folder.
fn module_paths(entry: &Path) -> Vec<&Path> {
    let folder = entry
        .parent()
        .filter(|_| drakeflake_file::settings_folder(entry).is_none());

    core::iter::once(entry).chain(folder).collect()
}

fn missing_space(answer: &str) -> Option<Space> {
    let need = Upcoming::parse(answer).unpacked_bytes()?;
    let free = space_at(NIX_STORE)?.free;
    (need > free).then_some(Space { need, free })
}

#[cfg(test)]
mod tests;
