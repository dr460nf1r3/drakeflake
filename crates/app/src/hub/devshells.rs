//! The development shells of a project folder, which has nothing to do with the loaded system.

mod folder;
mod plan;

use core::time::Duration;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_exec::Invocation;
use drakeflake_flake::{
    DevShell, FlakeError, NIX_FEATURES, ShellFacts, check_shell, read_shells, shell_installable,
};
use drakeflake_render::{PackageAttr, shell_quote};
pub use folder::{Contents, Folder, chosen_folder};
pub use plan::{NewShell, PackageChange, ShellPlan, plan_new, plan_packages};

use super::argv::{arg, echo};
use super::changeset::{ENVRC, FileError, Progress, inside};
use super::commit::ensure_repository;
use super::operations::{Exclusive, Operation, Outcome};
use super::terminal::{self, command_line};
use super::{Hub, HubError, Reply, Ticket, find_program};

const DIRENV: &str = "direnv";
const DIRENV_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug)]
pub enum DevShellsMsg {
    /// Another flake or host is loading.
    Reset,
    Read(Reply<Shells, FlakeError>),
    Planned(Reply<Box<ShellPlan>, FileError>),
    Written(Outcome),
    /// Whether the shell with the change in it evaluates.
    Checked(Result<(), String>),
    /// Why direnv does not load the new `.envrc`.
    NotAllowed(String),
}

#[derive(Debug, Default)]
pub struct Shells {
    pub shells: Vec<Shell>,
    pub other_platforms: usize,
}

#[derive(Debug)]
pub struct Shell {
    pub name: String,
    pub facts: Result<ShellFacts, String>,
    /// What the file lists by name, or why its list cannot be changed.
    pub listed: Result<Vec<PackageAttr>, String>,
}

impl Exclusive {
    fn write_shell(&self, plan: &ShellPlan) -> Outcome {
        let mail = &self.mail().dev_shells;

        if plan.repository
            && let Err(error) = ensure_repository(self.nix().context(), &plan.dir)
        {
            self.console()
                .error(format!("The git repository was not created: {error}"));
            mail.post(DevShellsMsg::Written(Outcome::Failed));
            return Outcome::Failed;
        }

        let outcome = self.write_changes(&plan.changes, |progress| {
            if let Progress::Written(outcome) = progress {
                mail.post(DevShellsMsg::Written(outcome));
            }
        });

        if !outcome.is_success() {
            return outcome;
        }

        let Some(shell) = &plan.shell else {
            return outcome;
        };

        let checked = self.check(&plan.dir, shell);
        let is_ready = checked.is_ok();
        mail.post(DevShellsMsg::Checked(checked));

        if plan.allow
            && is_ready
            && let Err(error) = self.allow_envrc(&plan.dir)
        {
            self.console()
                .error(format!("{ENVRC} was not allowed: {error}"));
            mail.post(DevShellsMsg::NotAllowed(error));
        }

        outcome
    }

    fn check(&self, dir: &Path, shell: &str) -> Result<(), String> {
        let _activity = self.console().activity("dev-shells", "Checking the shell…");

        let checked = installable(shell)
            .map_err(str::to_owned)
            .and_then(|installable| {
                check_shell(self.nix(), dir, &installable).map_err(|error| error.to_string())
            });

        match &checked {
            Ok(()) => self
                .console()
                .log(format!("The shell {shell} can be evaluated.")),
            Err(error) => self
                .console()
                .error(format!("The shell {shell} cannot be evaluated: {error}")),
        }

        checked
    }

    /// Only for the text of the app, since direnv runs the file on every visit from then on.
    fn allow_envrc(&self, dir: &Path) -> Result<(), String> {
        if !std::fs::read_to_string(dir.join(ENVRC))
            .is_ok_and(|text| text == drakeflake_devshell::ENVRC_TEXT)
        {
            return Err("It was edited in the meantime.".to_owned());
        }

        let args = ["allow", ENVRC].map(arg);
        self.console().log(echo(OsStr::new(DIRENV), &args));

        let answer = self
            .nix()
            .context()
            .run(Invocation::new(DIRENV, args, DIRENV_TIMEOUT).cwd(Some(dir)))
            .map_err(|error| error.to_string())?;

        if answer.success() {
            Ok(())
        } else {
            Err(answer.stderr().trim().to_owned())
        }
    }
}

/// The folder of the loaded flake.
pub fn loaded_folder(hub: &Hub) -> Option<PathBuf> {
    let dir = hub.target()?.local_dir()?;
    Some(dir.canonicalize().unwrap_or(dir))
}

pub fn has_direnv() -> bool {
    find_program(DIRENV).is_some()
}

/// Evaluates the code of the project, so only call it for a folder that the user opened.
pub fn read(hub: &Arc<Hub>, dir: PathBuf) -> Ticket {
    hub.ask(
        "dev-shells",
        move |job| {
            let _activity = job
                .hub
                .console()
                .activity("dev-shells", "Reading the dev shells…");

            let found = read_shells(&job.nix, &dir)?;

            Ok(Shells {
                shells: with_lists(&dir, found.shells),
                other_platforms: found.other_platforms,
            })
        },
        |mail, reply| mail.dev_shells.post(DevShellsMsg::Read(reply)),
    )
}

fn with_lists(dir: &Path, shells: Vec<DevShell>) -> Vec<Shell> {
    let text = inside(dir, Path::new(FLAKE_FILE))
        .and_then(|file| file.read_own())
        .map_err(|error| error.to_string());

    shells
        .into_iter()
        .map(|shell| Shell {
            listed: text.as_ref().map_err(Clone::clone).and_then(|text| {
                drakeflake_edit::shell_packages(text, &shell.name)
                    .map_err(|error| error.to_string())
            }),
            facts: shell.facts.map_err(|error| error.to_string()),
            name: shell.name,
        })
        .collect()
}

/// Nix builds the shell in the terminal, where it can also ask about the settings of the flake.
pub fn open(dir: &Path, name: &str) -> Result<(), HubError> {
    let installable = installable(name).map_err(HubError::invalid)?;

    terminal::open(&script(dir, &installable)).map_err(|error| HubError::Library(Box::new(error)))
}

fn installable(name: &str) -> Result<String, &'static str> {
    shell_installable(name).ok_or("Nix has no way to open a shell with this name.")
}

fn script(dir: &Path, installable: &str) -> String {
    let mut words = vec![arg("nix")];
    words.extend(NIX_FEATURES.iter().map(arg));
    words.extend(["develop", installable].map(arg));

    let run = format!(
        "cd {} && {}",
        shell_quote(&dir.to_string_lossy()),
        command_line(&words)
    );

    terminal::wait_after(&run)
}

pub fn write(hub: &Arc<Hub>, plan: ShellPlan) -> Result<(), HubError> {
    hub.spawn_exclusive(Operation::DevShell, move |run| run.write_shell(&plan))
}

#[cfg(test)]
mod tests;
