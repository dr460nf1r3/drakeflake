//! The pull requests the user follows, for the Pull Requests page.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use drakeflake_exec::Context;
use drakeflake_flake::SystemKind;
pub use drakeflake_pulls::PullsError;
use drakeflake_pulls::{
    Board, Checked, Closed, Github, Login, PullReference, Repo, Sources, Store, Tracked,
};
use drakeflake_render::PackageAttr;

use super::fleet::now;
use super::job::Job;
use super::{CacheRoot, Hub, Reply, Ticket, lock};

/// Held from reading the list to sending it, so the newest list is also the last one to arrive.
static SHOWING: Mutex<()> = Mutex::new(());

#[derive(Debug)]
pub enum PullsMsg {
    /// The page cannot work with this flake.
    Unavailable(PullsError),
    Shown {
        sources: Sources,
        pulls: Vec<Tracked>,
        /// Where an unreadable list was moved to.
        set_aside: Option<PathBuf>,
    },
    Checked(Reply<Checked, PullsError>),
    Added(Reply<Checked, PullsError>),
    /// Packages a pull request of nixpkgs may change.
    Suggested(u32, Vec<PackageAttr>),
    /// Stop Tracking or Clear Done could not be stored.
    EditFailed(PullsError),
}

/// Whether requests use the token of the GitHub CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginUse {
    Anonymous,
    GithubCli,
}

impl LoginUse {
    pub(super) fn login(self, exec: &Context) -> Login {
        match self {
            Self::Anonymous => Login::anonymous(),
            Self::GithubCli => Login::github_cli(exec),
        }
    }
}

pub fn load(hub: &Arc<Hub>) {
    hub.spawn_background("pulls-load", |hub, nix| {
        let about = Job::of_target(hub);

        if let Err(error) = open(&about, nix.context()).and_then(|board| show(&about, board)) {
            log::warn!("cannot show the pull requests: {error}");
            about.post(|mail| mail.pulls.post(PullsMsg::Unavailable(error)));
        }
    });
}

pub fn check(hub: &Arc<Hub>, closed: Closed, login: LoginUse) -> Ticket {
    hub.ask(
        "pulls-check",
        move |job| {
            let _activity = job
                .hub
                .console()
                .activity("pulls", "Checking pull requests…");

            let exec = job.nix.context();
            let about = Job::of_target(&job.hub);
            let board = open(&about, exec)?;
            let login = login.login(exec);
            let (checked, _) = board.check(Github::new(exec, &login), closed, now())?;
            show(&about, board)?;
            Ok(checked)
        },
        |mail, reply| mail.pulls.post(PullsMsg::Checked(reply)),
    )
}

/// `input` is empty unless the user chose between inputs of the same repository.
pub fn add(hub: &Arc<Hub>, reference: PullReference, input: String, login: LoginUse) -> Ticket {
    hub.ask(
        "pulls-add",
        move |job| {
            let _activity = job
                .hub
                .console()
                .activity("pulls", "Reading the pull request from GitHub…");

            let exec = job.nix.context();
            let about = Job::of_target(&job.hub);
            let board = open(&about, exec)?;
            let login = login.login(exec);
            let github = Github::new(exec, &login);
            let (checked, _) = board.add(github, reference, &input, now())?;
            show(&about, board)?;
            Ok(checked)
        },
        |mail, reply| mail.pulls.post(PullsMsg::Added(reply)),
    )
}

pub fn remove(hub: &Arc<Hub>, repo: Repo, number: u32) {
    edit(hub, move |pulls, _| {
        pulls.retain(|pull| !pull.is(&repo, number));
    });
}

pub fn clear_done(hub: &Arc<Hub>) {
    edit(hub, |pulls, sources| {
        pulls.retain(|pull| !sources.facts(pull).is_some_and(|facts| pull.is_done(facts)));
    });
}

fn edit(hub: &Arc<Hub>, change: impl FnOnce(&mut Vec<Tracked>, &Sources) + Send + 'static) {
    hub.spawn_persistent("pulls-edit", move |hub, nix| {
        let about = Job::of_target(hub);

        let edited = open(&about, nix.context()).and_then(|board| {
            board.edit(|pulls| change(pulls, board.sources()))?;
            show(&about, board)
        });

        if let Err(error) = edited {
            hub.mail.pulls.post(PullsMsg::EditFailed(error));
        }
    });
}

/// `about` is taken together with the target, so a list of a target that was left is never shown.
fn open(about: &Job, exec: &Context) -> Result<Board, PullsError> {
    let target = about.target.as_ref().ok_or(PullsError::NotLocal)?;
    let host = (target.kind == SystemKind::NixOs).then(|| target.host.as_str());

    Board::open(store(about.hub.caches())?, &target.flake, host, exec)
}

fn show(about: &Job, board: Board) -> Result<(), PullsError> {
    let _order = lock(&SHOWING);
    let loaded = board.load()?;

    about.post(|mail| {
        mail.pulls.post(PullsMsg::Shown {
            sources: board.into_sources(),
            pulls: loaded.pulls,
            set_aside: loaded.set_aside,
        });
    });

    Ok(())
}

#[cfg(not(test))]
fn store(_caches: &CacheRoot) -> Result<Store, PullsError> {
    Store::user().map_err(PullsError::NoState)
}

/// A test hub keeps the list in its temporary cache folder.
#[cfg(test)]
fn store(caches: &CacheRoot) -> Result<Store, PullsError> {
    let dir = caches.path().ok_or(PullsError::NotLocal)?;

    Ok(Store::at(dir.join("pull-requests.json")))
}

#[cfg(test)]
mod tests;
