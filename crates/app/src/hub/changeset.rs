//! The one way to change files of the user, alone or together with the generated files.

mod error;
mod generated;
mod inside;
mod place;
mod verdict;
mod write;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_checkup::{FLAKE_FILE, diff};
use drakeflake_exec::Context;
use drakeflake_render::OptionName;
pub use error::FileError;
pub use generated::Handover;
pub(super) use generated::load;
pub(super) use inside::{inside, shown_name};
pub(super) use place::ENVRC;
use place::{put, untrack};
pub use verdict::{Check, Expected, Verdict};
pub(super) use verdict::{json, split, unchanged};

use super::operations::{Operation, Outcome};
use super::{Hub, HubError};

pub(super) const LOCK_FILE: &str = "flake.lock";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// Relative to the folder of the set.
    pub file: String,
    /// Empty for a file that the change creates.
    pub before: String,
    /// Empty for a file that goes away.
    pub after: String,
    pub diff: String,
}

impl FileChange {
    /// Checked by Nix itself before it is offered.
    pub fn new(
        exec: &Context,
        file: String,
        before: String,
        after: String,
    ) -> Result<Self, FileError> {
        if before == after {
            return Err(FileError::SameValue);
        }

        if let Err(error) = drakeflake_file::check_syntax(exec, &after) {
            return Err(FileError::Syntax { file, error });
        }

        Self::unchecked(exec, file, before, after)
    }

    /// For a file without Nix, and a generated one, which a save checks, and which can go away.
    pub(super) fn unchecked(
        exec: &Context,
        file: String,
        before: String,
        after: String,
    ) -> Result<Self, FileError> {
        Ok(Self {
            diff: diff(exec, &before, &after)?,
            file,
            before,
            after,
        })
    }

    fn reversed(self) -> Self {
        Self {
            file: self.file,
            before: self.after,
            after: self.before,
            diff: String::new(),
        }
    }
}

/// Which values are read again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Affects {
    /// The options that a file sets now, or no longer.
    Options(Vec<OptionName>),
    #[default]
    Anything,
}

/// Changes of files that belong together. All of them are written, or none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    own: Vec<FileChange>,
    affects: Affects,
    checks: Vec<Check>,
    generated: Option<(Box<Handover>, InGit)>,
    project: Option<Project>,
}

/// A folder that has nothing to do with the loaded system, so no write there loads anything again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub dir: PathBuf,
    /// Inputs and the exact address that a new `flake.lock` gets for them.
    pub locked: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InGit {
    /// One half without the other would lose the setting.
    Together,
    Left,
}

impl ChangeSet {
    pub const fn new(own: Vec<FileChange>, affects: Affects) -> Self {
        Self {
            own,
            affects,
            checks: Vec::new(),
            generated: None,
            project: None,
        }
    }

    /// The files are in the folder of a project and not in the loaded flake.
    pub fn in_project(self, project: Project) -> Self {
        Self {
            project: Some(project),
            ..self
        }
    }

    pub fn checked(self, checks: Vec<Check>) -> Self {
        Self { checks, ..self }
    }

    /// A setting goes from one side to the other, so the files are committed together.
    pub fn moving(self, handover: Handover) -> Self {
        Self {
            generated: Some((Box::new(handover), InGit::Together)),
            ..self
        }
    }

    /// The generated files change too, and no commit is made.
    pub fn with_generated(self, handover: Handover) -> Self {
        Self {
            generated: Some((Box::new(handover), InGit::Left)),
            ..self
        }
    }

    pub fn own(&self) -> &[FileChange] {
        &self.own
    }

    pub fn generated(&self) -> &[FileChange] {
        self.generated
            .as_ref()
            .map_or(&[], |(handover, _)| &handover.files)
    }

    pub fn files(&self) -> impl Iterator<Item = &FileChange> {
        self.own.iter().chain(self.generated())
    }

    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    #[cfg(test)]
    pub fn state_after(&self) -> Option<&drakeflake_state::ManagedState> {
        self.generated.as_ref().map(|(handover, _)| &handover.after)
    }

    pub(super) const fn is_committed(&self) -> bool {
        !matches!(self.generated, Some((_, InGit::Left)))
    }

    pub const fn is_move(&self) -> bool {
        matches!(self.generated, Some((_, InGit::Together)))
    }

    #[must_use = "only turns the changes around"]
    pub fn reversed(self) -> Self {
        Self {
            own: self.own.into_iter().map(FileChange::reversed).collect(),
            affects: self.affects,
            checks: Vec::new(),
            generated: self
                .generated
                .map(|(handover, in_git)| (Box::new(handover.reversed()), in_git)),
            project: self.project,
        }
    }

    pub(super) const fn sets_own_options(&self) -> bool {
        !self.own.is_empty() && matches!(self.affects, Affects::Options(_))
    }

    /// A project is only locked when it begins, since later changes leave its inputs alone.
    fn changes_inputs(&self) -> bool {
        self.flake_file()
            .is_some_and(|change| self.project.is_none() || change.before.is_empty())
    }

    fn removes_flake(&self) -> bool {
        self.flake_file()
            .is_some_and(|change| change.after.is_empty())
    }

    fn flake_file(&self) -> Option<&FileChange> {
        self.own.iter().find(|change| change.file == FLAKE_FILE)
    }
}

/// `Written` is told once, and `Verified` after it when there is something to check.
#[derive(Debug)]
pub enum Progress {
    Written(Outcome),
    Verified(Verdict),
}

pub(super) fn flake_folder(hub: &Hub) -> Result<PathBuf, HubError> {
    hub.target()
        .and_then(|target| target.local_dir())
        .ok_or(HubError::NoLocalFlake)
}

pub(super) fn write(
    hub: &Arc<Hub>,
    operation: Operation,
    set: ChangeSet,
    tell: impl Fn(&Hub, Progress) + Send + 'static,
) -> Result<(), HubError> {
    if set.project.is_none() {
        flake_folder(hub)?;
    }

    hub.spawn_exclusive(operation, move |run| {
        run.write_changes(&set, |progress| tell(run.hub(), progress))
    })
}
