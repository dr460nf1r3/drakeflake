//! The pull requests the user follows, for the Pull Requests page.

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_flake::SystemKind;
pub use drakeflake_pulls::PullsError;
use drakeflake_pulls::{
    Board, Checked, Closed, Github, Login, PullReference, Repo, Sources, Store, Tracked,
};
use drakeflake_render::PackageAttr;

use super::fleet::now;
use super::{CacheRoot, Hub};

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
    Checked(Result<Checked, PullsError>),
    Added(Result<Checked, PullsError>),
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
        let loaded = open(hub, nix.context()).and_then(|board| {
            let loaded = board.load()?;
            Ok((board, loaded))
        });

        hub.mail.pulls.post(match loaded {
            Ok((board, loaded)) => PullsMsg::Shown {
                sources: board.into_sources(),
                pulls: loaded.pulls,
                set_aside: loaded.set_aside,
            },
            Err(error) => {
                log::warn!("cannot show the pull requests: {error}");
                PullsMsg::Unavailable(error)
            }
        });
    });
}

pub fn check(hub: &Arc<Hub>, closed: Closed, login: LoginUse) {
    hub.spawn_persistent("pulls-check", move |hub, nix| {
        let _activity = hub.console().activity("pulls", "Checking pull requests…");
        let exec = nix.context();

        let result = open(hub, exec).and_then(|board| {
            let login = login.login(exec);
            let (checked, pulls) = board.check(Github::new(exec, &login), closed, now())?;
            show(hub, board, pulls);
            Ok(checked)
        });

        hub.mail.pulls.post(PullsMsg::Checked(result));
    });
}

/// `input` is empty unless the user chose between inputs of the same repository.
pub fn add(hub: &Arc<Hub>, reference: PullReference, input: String, login: LoginUse) {
    hub.spawn_persistent("pulls-add", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("pulls", "Reading the pull request from GitHub…");

        let exec = nix.context();

        let result = open(hub, exec).and_then(|board| {
            let login = login.login(exec);
            let github = Github::new(exec, &login);
            let (checked, pulls) = board.add(github, reference, &input, now())?;
            show(hub, board, pulls);
            Ok(checked)
        });

        hub.mail.pulls.post(PullsMsg::Added(result));
    });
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
        let edited = open(hub, nix.context()).and_then(|board| {
            let pulls = board.edit(|pulls| change(pulls, board.sources()))?;
            show(hub, board, pulls);
            Ok(())
        });

        if let Err(error) = edited {
            hub.mail.pulls.post(PullsMsg::EditFailed(error));
        }
    });
}

fn open(hub: &Hub, exec: &Context) -> Result<Board, PullsError> {
    let target = hub.target().ok_or(PullsError::NotLocal)?;
    let host = (target.kind == SystemKind::NixOs).then(|| target.host.as_str());

    Board::open(store(hub.caches())?, &target.flake, host, exec)
}

fn show(hub: &Hub, board: Board, pulls: Vec<Tracked>) {
    hub.mail.pulls.post(PullsMsg::Shown {
        sources: board.into_sources(),
        pulls,
        set_aside: None,
    });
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
