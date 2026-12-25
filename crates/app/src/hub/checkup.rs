//! Leftovers in the files of the flake, and those files once they are fixed.

pub mod inputs;
pub mod useless;

use core::fmt;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_checkup::{
    CheckupError, Finding, Fix, SourceFile, Tool, fixed, input_findings, package_findings, run_tool,
};
use drakeflake_evaluate::Cache;
use drakeflake_exec::{CancelToken, Context};
use drakeflake_flake::{FlakeError, SystemKind, Target};
use drakeflake_plan::has_generated_header;
use drakeflake_render::OptionName;

use super::changeset::{self, ChangeSet, FileChange, FileError, Progress, inside};
use super::ids::PlanNumber;
use super::operations::{Operation, Outcome};
use super::system::module_kind;
use super::{Hub, HubError, find_program};

#[derive(Debug)]
pub enum CheckupMsg {
    /// Another flake or host is loading.
    Reset,
    Checked(Result<Checkup, CheckupFailure>),
    Planned {
        number: PlanNumber,
        result: Result<ChangeSet, CheckupFailure>,
        /// Which settings stay after all, and why.
        notes: Vec<String>,
    },
    Applied(Outcome),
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

#[derive(Debug)]
pub enum CheckupFailure {
    NotLocal,
    Check(CheckupError),
    Flake(FlakeError),
    File(FileError),
    Unproven(String),
}

impl CheckupFailure {
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::NotLocal | Self::Unproven(_) => false,
            Self::Check(error) => error.is_cancelled(),
            Self::Flake(error) => error.is_cancelled(),
            Self::File(error) => error.is_cancelled(),
        }
    }
}

impl fmt::Display for CheckupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Only a flake in a local folder can be checked."),
            Self::Check(error) => error.fmt(f),
            Self::Flake(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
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
            Self::File(error) => Some(error),
        }
    }
}

impl From<CheckupError> for CheckupFailure {
    fn from(error: CheckupError) -> Self {
        Self::Check(error)
    }
}

impl From<FileError> for CheckupFailure {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<FlakeError> for CheckupFailure {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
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
            let affects = useless::affects(&proven.fixes);
            let changes = planned(nix.context(), &dir, proven.fixes)?;
            useless::check_unedited(&proven.texts, &changes)?;
            Ok(ChangeSet::new(changes, affects))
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

pub fn apply(hub: &Arc<Hub>, set: ChangeSet) -> Result<(), HubError> {
    changeset::write(
        hub,
        Operation::FixFlake,
        set,
        |hub, progress| match progress {
            Progress::Written(outcome) => hub.mail().checkup.post(CheckupMsg::Applied(outcome)),
            Progress::Verified(_) => {}
        },
    )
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
    cache.values(&kind.into()).map_or_else(Vec::new, |values| {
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
            Err(error) if error.is_cancelled() => return Err(error),
            Err(error) => refused = Some(error),
        }
    }

    match refused {
        Some(error) if changes.is_empty() => Err(error),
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
) -> Result<FileChange, CheckupFailure> {
    let (before, after) = texts(exec, dir, &file, fixes)?;
    Ok(FileChange::new(exec, file, before, after)?)
}

/// The file before and after the fixes.
fn texts(
    exec: &Context,
    dir: &Path,
    file: &str,
    fixes: &[Fix],
) -> Result<(String, String), CheckupFailure> {
    let before = inside(dir, Path::new(file))
        .and_then(|found| found.read())
        .inspect_err(|error| log::warn!("cannot read {file}: {error}"))
        .ok()
        .ok_or_else(|| CheckupError::NothingToFix(file.to_owned()))?;

    let after = fixed(exec, file, &before, fixes)?;

    Ok((before, after))
}

#[cfg(test)]
mod tests;
