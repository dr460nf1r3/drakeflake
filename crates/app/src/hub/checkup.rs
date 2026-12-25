//! Leftovers in the files of the flake, and those files once they are fixed.

pub mod inputs;
pub mod useless;

use core::fmt;
use core::str::FromStr as _;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_checkup::{
    CheckupError, FLAKE_FILE, Finding, Fix, SourceFile, Tool, diff, fixed, input_findings,
    package_findings, run_tool,
};
use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::VALUES_FILE;
use drakeflake_exec::{CancelToken, Context};
use drakeflake_flake::{FlakeError, SystemKind, Target};
use drakeflake_plan::has_generated_header;
use drakeflake_render::OptionName;
use drakeflake_store::ValueSnapshot;

use super::argv::{arg, echo};
use super::ids::PlanNumber;
use super::operations::{Exclusive, Outcome, Reporting};
use super::ownfiles::{OwnFilesMsg, inside};
use super::system::module_kind;
use super::{Hub, HubError, InputsMsg, find_program};

#[derive(Debug)]
pub enum CheckupMsg {
    /// Another flake or host is loading.
    Reset,
    Checked(Result<Checkup, CheckupFailure>),
    Planned {
        number: PlanNumber,
        result: Result<FixPlan, CheckupFailure>,
        /// Which settings stay after all, and why.
        notes: Vec<String>,
    },
    Applied(Outcome),
    Own(OwnFilesMsg),
    Useless(Result<Vec<Finding>, CheckupFailure>),
}

#[derive(Debug)]
pub struct Checkup {
    pub target: Target,
    pub dir: PathBuf,
    pub findings: Vec<Finding>,
    /// Tools that are not installed.
    pub missing: Vec<Tool>,
    /// What went wrong with the tools that are.
    pub problems: Vec<String>,
}

#[derive(Debug, Default)]
pub struct FixPlan {
    pub changes: Vec<FileChange>,
    /// Options that lose a setting.
    pub touched: Vec<OptionName>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// Relative to the flake folder.
    pub file: String,
    pub before: String,
    pub after: String,
    pub diff: String,
}

#[derive(Debug)]
pub enum CheckupFailure {
    NotLocal,
    Check(CheckupError),
    Flake(FlakeError),
    Unproven(String),
}

impl CheckupFailure {
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::NotLocal | Self::Unproven(_) => false,
            Self::Check(error) => error.is_cancelled(),
            Self::Flake(error) => error.is_cancelled(),
        }
    }
}

impl fmt::Display for CheckupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Only a flake in a local folder can be checked."),
            Self::Check(error) => error.fmt(f),
            Self::Flake(error) => error.fmt(f),
            Self::Unproven(reasons) => f.write_str(reasons),
        }
    }
}

impl core::error::Error for CheckupFailure {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::Unproven(_) => None,
            Self::Check(error) => Some(error),
            Self::Flake(error) => Some(error),
        }
    }
}

impl From<CheckupError> for CheckupFailure {
    fn from(error: CheckupError) -> Self {
        Self::Check(error)
    }
}

impl From<FlakeError> for CheckupFailure {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
    }
}

impl Exclusive {
    /// Puts every file back when one cannot be written or Nix refuses the inputs.
    pub(super) fn fix_files(&self, dir: &Path, changes: &[FileChange]) -> Outcome {
        let mut written: Vec<&FileChange> = Vec::new();

        for change in changes {
            if let Err(error) = write(dir, &change.file, &change.before, &change.after) {
                self.console()
                    .error(format!("{} was not changed: {error}", change.file));
                self.undo(dir, &written);
                return Outcome::Failed;
            }

            written.push(change);
            self.console().log(format!("Changed {}", change.file));
        }

        if !changes.iter().any(|change| change.file == FLAKE_FILE) {
            return Outcome::Succeeded;
        }

        let args: Vec<OsString> = drakeflake_flake::NIX_FEATURES
            .iter()
            .map(arg)
            .chain(["flake", "lock"].map(arg))
            .collect();

        self.console().log(echo(OsStr::new("nix"), &args));
        let locked = self.stream_pty(OsStr::new("nix"), &args, dir);

        if !locked.is_success() {
            self.undo(dir, &written);
        }

        locked
    }

    pub(super) fn undo(&self, dir: &Path, written: &[&FileChange]) {
        for change in written {
            match write(dir, &change.file, &change.after, &change.before) {
                Ok(()) => self.console().log(format!("Put back {}", change.file)),
                Err(error) => self
                    .console()
                    .error(format!("{} was not put back: {error}", change.file)),
            }
        }
    }
}

pub fn check(hub: &Arc<Hub>) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("check-up", move |hub, nix| {
        let _activity = hub.console().activity("check-up", "Checking the flake…");

        let result = local_target(hub)
            .and_then(|(target, dir)| {
                let used = package_files(&hub.caches().for_target(&target), target.kind);
                checkup(nix.context(), target, dir, &installed(), &used)
            })
            .inspect_err(|error| log::warn!("no check-up: {error}"));

        hub.post_about_target(epoch, |mail| mail.checkup.post(CheckupMsg::Checked(result)));
    })
}

pub fn plan(hub: &Arc<Hub>, number: PlanNumber, fixes: Vec<(String, Fix)>) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("plan-fixes", move |hub, nix| {
        let mut notes = Vec::new();

        let result = local_target(hub).and_then(|(target, dir)| {
            let proven = useless::proven(hub, nix, (&target, &dir), fixes, &mut notes)?;
            let touched = useless::options_of(&proven.fixes);
            let changes = planned(nix.context(), &dir, proven.fixes)?;
            useless::check_unedited(&proven.texts, &changes)?;
            Ok(FixPlan { changes, touched })
        });

        hub.post_about_target(epoch, |mail| {
            mail.checkup.post(CheckupMsg::Planned {
                number,
                result,
                notes,
            });
        });
    })
}

pub fn apply(hub: &Arc<Hub>, plan: FixPlan) -> Result<(), HubError> {
    let dir = hub
        .target()
        .and_then(|target| target.local_dir())
        .ok_or(HubError::NoLocalFlake)?;

    hub.spawn_exclusive("fix-flake", Reporting::Shown, move |run| {
        let changes_inputs = plan.changes.iter().any(|change| change.file == FLAKE_FILE);

        let outcome = if plan.touched.is_empty() {
            run.fix_files(&dir, &plan.changes)
        } else {
            run.write_and_reload(&dir, &plan.changes, plan.touched)
        };

        if changes_inputs && outcome.is_success() {
            run.mail().inputs.post(InputsMsg::Updated);
        }

        run.mail().checkup.post(CheckupMsg::Applied(outcome));
        outcome
    })
}

/// Only over the text the change was made from.
fn write(dir: &Path, file: &str, from: &str, to: &str) -> std::io::Result<()> {
    let path = inside(dir, Path::new(file))
        .map_err(std::io::Error::other)?
        .path;

    if std::fs::read_to_string(&path)? == from {
        drakeflake_fs::atomic_write(&path, to)
    } else {
        Err(std::io::Error::other("it was edited in the meantime"))
    }
}

fn local_target(hub: &Hub) -> Result<(Target, PathBuf), CheckupFailure> {
    let target = hub.target().ok_or(CheckupFailure::NotLocal)?;
    let dir = target.local_dir().ok_or(CheckupFailure::NotLocal)?;
    Ok((target, dir))
}

fn installed() -> Vec<Tool> {
    Tool::ALL
        .into_iter()
        .filter(|tool| find_program(tool.name()).is_some())
        .collect()
}

fn checkup(
    exec: &Context,
    target: Target,
    dir: PathBuf,
    installed: &[Tool],
    used: &[String],
) -> Result<Checkup, CheckupFailure> {
    let files = sources(exec, &dir);

    let locked = drakeflake_flake::lock::read_lock(&dir)
        .inspect_err(|error| log::warn!("the inputs are not checked: {error}"))
        .unwrap_or_default();

    let mut findings = input_findings(&files, &locked);
    findings.extend(package_findings(
        &files,
        module_kind(target.kind).packages_path(),
        used,
        |file| has_generated_header(&file.text),
    ));

    let own: Vec<SourceFile> = files
        .into_iter()
        .filter(|file| !has_generated_header(&file.text))
        .collect();

    let mut problems = Vec::new();

    for &tool in installed {
        match run_tool(exec, tool, &dir, &own) {
            Ok(found) => findings.extend(found),
            Err(error) if error.is_cancelled() => return Err(error.into()),
            Err(error) => problems.push(error.to_string()),
        }
    }

    findings.sort_by(|first, second| {
        let key = |found: &Finding| (found.kind.clone(), found.file.clone(), found.site.line);
        key(first).cmp(&key(second))
    });

    Ok(Checkup {
        missing: Tool::ALL
            .into_iter()
            .filter(|tool| !installed.contains(tool))
            .collect(),
        target,
        dir,
        findings,
        problems,
    })
}

fn package_files(cache: &Cache, kind: SystemKind) -> Vec<String> {
    cache
        .read_parsed(VALUES_FILE, ValueSnapshot::from_str)
        .map_or_else(Vec::new, |values| {
            let packages = module_kind(kind).packages_path();
            values.user_files(&OptionName::new(packages)).to_vec()
        })
}

fn sources(exec: &Context, dir: &Path) -> Vec<SourceFile> {
    drakeflake_file::nix_files(exec, dir)
        .into_iter()
        .filter_map(|path| {
            Some(SourceFile {
                name: path.strip_prefix(dir).ok()?.to_str()?.to_owned(),
                text: std::fs::read_to_string(&path).ok()?,
            })
        })
        .collect()
}

/// A file that cannot be fixed only counts when no other can.
fn planned(
    exec: &Context,
    dir: &Path,
    fixes: Vec<(String, Fix)>,
) -> Result<Vec<FileChange>, CheckupFailure> {
    let mut by_file: BTreeMap<String, Vec<Fix>> = BTreeMap::new();

    for (file, fix) in fixes {
        by_file.entry(file).or_default().push(fix);
    }

    let mut changes = Vec::new();
    let mut refused = None;

    for (file, wanted) in by_file {
        match change(exec, dir, file, &wanted) {
            Ok(change) => changes.push(change),
            Err(error) if error.is_cancelled() => return Err(error.into()),
            Err(error) => refused = Some(error),
        }
    }

    match refused {
        Some(error) if changes.is_empty() => Err(error.into()),
        Some(error) => {
            log::warn!("{error}");
            Ok(changes)
        }
        None => Ok(changes),
    }
}

fn change(
    exec: &Context,
    dir: &Path,
    file: String,
    fixes: &[Fix],
) -> Result<FileChange, CheckupError> {
    let before = inside(dir, Path::new(&file))
        .and_then(|found| found.read())
        .inspect_err(|error| log::warn!("cannot read {file}: {error}"))
        .ok()
        .ok_or_else(|| CheckupError::NothingToFix(file.clone()))?;

    let after = fixed(exec, &file, &before, fixes)?;

    Ok(FileChange {
        diff: diff(exec, &before, &after)?,
        file,
        before,
        after,
    })
}

#[cfg(test)]
mod tests;
