//! A home is built and activated by its user, so nothing here needs root.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::LineSink;
use drakeflake_flake::Target;

use super::{REVIEW_NEEDS_NH, System};
use crate::hub::argv::{arg, echo};
use crate::hub::operations::{Exclusive, Operation, Outcome};
use crate::hub::rebuild::Rebuild;
use crate::hub::{ConsoleMsg, Hub, HubError, Mode, find_program, unapplied};

const BACKUP_EXTENSION: &str = "backup";
const EXISTING: &str = "Existing file '";
const CLOBBERED: &str = "' would be clobbered";

/// What the activation does with a file of the user in the place of a managed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backups {
    Refuse,
    Make,
}

/// Why Home Manager refused to change the home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeConflict {
    InTheWay(String),
    /// Moving the file away would overwrite this earlier backup.
    BackupExists(String),
    /// Home Manager never moves a link away, not even with backups.
    LinkInTheWay(String),
}

/// The last switch, so another try with backups does the same again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeAttempt {
    target: Target,
    /// Set when it went back to an older generation.
    generation: Option<PathBuf>,
}

impl HomeConflict {
    fn read(line: &str) -> Option<Self> {
        let (_, rest) = line.split_once(EXISTING)?;
        let (path, end) = rest.split_once(CLOBBERED)?;

        Some(if end.starts_with(" by backing up '") {
            Self::BackupExists(path.to_owned())
        } else if Path::new(path).is_symlink() {
            Self::LinkInTheWay(path.to_owned())
        } else {
            Self::InTheWay(path.to_owned())
        })
    }
}

pub(super) fn review(run: &Exclusive, target: &Target, dir: &Path) -> Outcome {
    let Some(nh) = find_program("nh") else {
        run.console().error(REVIEW_NEEDS_NH);
        return Outcome::Failed;
    };

    remember(run, None);

    let args = review_args(dir, target.host.as_str());
    run.console().log(echo(OsStr::new("nh"), &args));
    run.stream_pty_lines(nh.as_os_str(), &args, dir, conflicts(run))
}

/// Without `-c`, nh looks for a name it makes up from the user and the machine.
fn review_args(dir: &Path, name: &str) -> Vec<OsString> {
    vec![
        arg(System::Home.nh_subcommand()),
        arg("switch"),
        arg(dir),
        arg("-c"),
        arg(name),
        arg("-S"),
        arg("--ask"),
    ]
}

pub(super) fn rebuild(run: &Exclusive, request: Rebuild<'_>, backups: Backups) -> Outcome {
    remember(run, None);

    match run.build(request.installable, request.system, request.flake_dir) {
        Ok(home) => run.in_work_dir(|dir| activate(run, &home, backups, dir)),
        Err(failed) => failed,
    }
}

pub(super) fn activate_generation(run: &Exclusive, generation: &Path) -> Outcome {
    remember(run, Some(generation));
    run.in_work_dir(|dir| activate(run, generation, Backups::Refuse, dir))
}

fn remember(run: &Exclusive, generation: Option<&Path>) {
    let attempt = run.hub().target().map(|target| HomeAttempt {
        target,
        generation: generation.map(Path::to_path_buf),
    });

    run.hub().session().set_home_attempt(attempt);
}

/// The script checks the user and the home folder itself, and sets the profile.
fn activate(run: &Exclusive, home: &Path, backups: Backups, dir: &Path) -> Outcome {
    let (program, args) = activation(home, backups);

    run.console().log(echo(&program, &args));
    run.watching_units(Mode::Switch, || {
        run.stream_pty_lines(&program, &args, dir, conflicts(run))
    })
}

fn activation(home: &Path, backups: Backups) -> (OsString, Vec<OsString>) {
    let script = arg(home.join("activate"));

    match backups {
        Backups::Refuse => (script, Vec::new()),
        Backups::Make => (
            arg("env"),
            vec![
                arg(format!("HOME_MANAGER_BACKUP_EXT={BACKUP_EXTENSION}")),
                script,
            ],
        ),
    }
}

fn conflicts(run: &Exclusive) -> LineSink {
    let hub = Arc::clone(run.hub());

    LineSink::new(move |line| {
        if let Some(conflict) = HomeConflict::read(line) {
            hub.mail()
                .console
                .post(ConsoleMsg::HomeConflict(Some(conflict)));
        }
    })
}

/// A rebuild builds again, because the files of the flake may have changed since.
pub fn retry_with_backups(hub: &Arc<Hub>) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;
    let can = hub.capabilities();

    if can.whole_system() || !can.rebuild.contains(&Mode::Switch) {
        return Err(HubError::invalid(
            "Only your own Home Manager configuration can make backups.",
        ));
    }

    let attempt = hub
        .session()
        .home_attempt()
        .filter(|attempt| attempt.target == target)
        .ok_or_else(|| HubError::invalid("Switch to this home once more first."))?;

    hub.spawn_exclusive(Operation::Rebuild, move |run| {
        if let Some(generation) = &attempt.generation {
            let outcome = run.in_work_dir(|dir| activate(run, generation, Backups::Make, dir));
            unapplied::post_selected(run);
            return outcome;
        }

        let outcome = run.rebuild_with(&target, Mode::Switch, |request| {
            rebuild(run, request, Backups::Make)
        });

        unapplied::ended(run, &target, Mode::Switch, outcome);
        outcome
    })
}

#[cfg(test)]
mod tests;
