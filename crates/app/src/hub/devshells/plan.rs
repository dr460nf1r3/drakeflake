use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_devshell::Template;
use drakeflake_edit::{add_to_shell, remove_from_shell};
use drakeflake_flake::lock::{SharedNixpkgs, read_lock};
use drakeflake_render::PackageAttr;

use super::super::changeset::{
    Affects, ChangeSet, ENVRC, FileChange, FileError, LOCK_FILE, Project, inside,
};
use super::super::job::Job;
use super::{DevShellsMsg, Hub, Ticket};

const NIXPKGS: &str = "nixpkgs";

/// For a project without a system to share the packages of.
const FALLBACK: &str = "github:NixOS/nixpkgs/nixos-unstable";

#[derive(Debug, Clone)]
pub struct NewShell {
    pub dir: PathBuf,
    pub template: Template,
    pub packages: Vec<PackageAttr>,
    /// Create a git repository first.
    pub repository: bool,
    /// Tell direnv to trust the `.envrc` that is written.
    pub allow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageChange {
    Add(PackageAttr),
    Remove(PackageAttr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellPlan {
    pub dir: PathBuf,
    pub changes: ChangeSet,
    /// Evaluated after the write.
    pub shell: Option<String>,
    pub repository: bool,
    pub allow: bool,
}

impl ShellPlan {
    #[must_use = "only turns the changes around"]
    pub fn reversed(self) -> Self {
        Self {
            dir: self.dir,
            changes: self.changes.reversed(),
            shell: None,
            repository: false,
            allow: false,
        }
    }
}

pub fn plan_new(hub: &Arc<Hub>, new: NewShell) -> Ticket {
    ask(hub, move |job| new_project(job, new))
}

pub fn plan_packages(hub: &Arc<Hub>, dir: PathBuf, shell: String, change: PackageChange) -> Ticket {
    ask(hub, move |job| other_packages(job, dir, shell, &change))
}

fn ask(
    hub: &Arc<Hub>,
    plan: impl FnOnce(&Job) -> Result<ShellPlan, FileError> + Send + 'static,
) -> Ticket {
    hub.ask(
        "dev-shells-plan",
        move |job| {
            let _activity = job
                .hub
                .console()
                .activity("dev-shells", "Preparing the change…");

            plan(job).map(Box::new)
        },
        |mail, reply| mail.dev_shells.post(DevShellsMsg::Planned(reply)),
    )
}

fn new_project(job: &Job, new: NewShell) -> Result<ShellPlan, FileError> {
    for file in [FLAKE_FILE, LOCK_FILE] {
        if new.dir.join(file).symlink_metadata().is_ok() {
            return Err(FileError::Exists(file.to_owned()));
        }
    }

    let shared = shared_nixpkgs(job);
    let url = shared.as_ref().map_or(FALLBACK, |shared| &shared.url);
    let text = new
        .template
        .flake(url, &new.packages)
        .map_err(FileError::other)?;

    let exec = job.nix.context();
    let mut files = vec![FileChange::new(
        exec,
        FLAKE_FILE.to_owned(),
        String::new(),
        text,
    )?];

    let writes_envrc = new.dir.join(ENVRC).symlink_metadata().is_err();

    if writes_envrc {
        files.push(FileChange::unchecked(
            exec,
            ENVRC.to_owned(),
            String::new(),
            drakeflake_devshell::ENVRC_TEXT.to_owned(),
        )?);
    }

    let changes = ChangeSet::new(files, Affects::Anything).in_project(Project {
        dir: new.dir.clone(),
        locked: shared
            .map(|shared| (NIXPKGS.to_owned(), shared.locked))
            .into_iter()
            .collect(),
    });

    Ok(ShellPlan {
        dir: new.dir,
        changes,
        shell: Some(Template::SHELL.to_owned()),
        repository: new.repository,
        allow: new.allow && writes_envrc,
    })
}

fn shared_nixpkgs(job: &Job) -> Option<SharedNixpkgs> {
    let dir = job.target.as_ref()?.local_dir()?;

    let inputs = read_lock(&dir)
        .inspect_err(|error| log::debug!("the project gets a nixpkgs of its own: {error}"))
        .ok()?;

    SharedNixpkgs::of(&inputs)
}

fn other_packages(
    job: &Job,
    dir: PathBuf,
    shell: String,
    change: &PackageChange,
) -> Result<ShellPlan, FileError> {
    let file = inside(&dir, Path::new(FLAKE_FILE))?;
    let before = file.read_own()?;

    let after = match change {
        PackageChange::Add(package) => add_to_shell(&before, &shell, package),
        PackageChange::Remove(package) => remove_from_shell(&before, &shell, package),
    }
    .map_err(FileError::other)?;

    let edited = FileChange::new(job.nix.context(), file.name, before, after)?;
    let changes = ChangeSet::new(vec![edited], Affects::Anything);

    // The system has to be read again when its own flake changes.
    let changes = if super::loaded_folder(&job.hub).as_ref() == Some(&dir) {
        changes
    } else {
        changes.in_project(Project {
            dir: dir.clone(),
            locked: Vec::new(),
        })
    };

    Ok(ShellPlan {
        dir,
        changes,
        shell: Some(shell),
        repository: false,
        allow: false,
    })
}
