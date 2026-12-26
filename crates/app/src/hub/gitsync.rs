//! The branch of the flake and its upstream: fetch it, and fast-forward to it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_git::{
    Checkout, Commits, Distance, Head, Repository, RepositoryError, Revision, Upstream,
};

use super::argv::{arg, echo};
use super::operations::{Exclusive, Operation, Outcome};
use super::{GenerationsMsg, Hub, HubError, Mailboxes};

const FILES_NAMED: usize = 5;

#[derive(Debug)]
pub enum SyncMsg {
    Read(Followable),
    /// Why the last fetch or pull did not work.
    Stopped(String),
    Pulled,
}

#[derive(Debug)]
pub enum Followable {
    NotLocal,
    Repository(Result<Synced, RepositoryError>),
}

#[derive(Debug)]
pub struct Synced {
    pub checkout: Checkout,
    pub incoming: Vec<Revision>,
}

pub(super) enum Stop {
    Cancelled,
    Because(String),
}

impl Exclusive {
    fn fetch_upstream(&self, dir: &Path) -> Result<(), Stop> {
        let repository = Repository::at(self.nix().context(), dir);
        let (branch, _) = followed(repository)?;

        let remote = repository
            .remote_of(&branch)
            .ok_or_else(|| Stop::Because(format!("Git names no remote for {branch}.")))?;

        self.git(dir, &["fetch", "--", &remote], || {
            format!("Fetching {remote} failed. The Console shows what git said.")
        })
    }

    /// Hooks of the repository run as in a terminal, because Git LFS checks out its files in one.
    fn fast_forward(&self, dir: &Path) -> Result<(), Stop> {
        let repository = Repository::at(self.nix().context(), dir);
        let (branch, Upstream { name, distance }) = followed(repository)?;

        let Some(Distance { ahead, behind }) = distance else {
            return Err(Stop::Because(format!("{name} was not fetched yet.")));
        };

        if behind == 0 {
            self.console()
                .log(format!("{branch} already has every commit of {name}."));
            return Ok(());
        }

        if ahead > 0 {
            return Err(Stop::Because(format!(
                "{branch} and {name} have diverged. Merge or rebase in a terminal."
            )));
        }

        let merge = [
            "merge",
            "--ff-only",
            "--no-autostash",
            "--no-overwrite-ignore",
            "@{upstream}",
        ];

        self.git(dir, &merge, || refusal(&repository.changed_on_both()))?;
        post(self.mail(), SyncMsg::Pulled);
        Ok(())
    }

    pub(super) fn git(
        &self,
        dir: &Path,
        args: &[&str],
        failed: impl FnOnce() -> String,
    ) -> Result<(), Stop> {
        let program = OsStr::new("git");
        let args: Vec<OsString> = args.iter().map(arg).collect();
        self.console().log(echo(program, &args));

        match self.stream_pty(program, &args, dir) {
            Outcome::Succeeded => Ok(()),
            Outcome::Cancelled => Err(Stop::Cancelled),
            Outcome::Failed => Err(Stop::Because(failed())),
        }
    }
}

pub fn load(hub: &Arc<Hub>) {
    hub.tell_about_target("git-sync", |job, target| {
        let found = target.local_dir().map_or(Followable::NotLocal, |dir| {
            let repository = Repository::at(job.nix.context(), &dir);

            Followable::Repository(repository.checkout().map(|checkout| Synced {
                checkout,
                incoming: repository.commits(Commits::Incoming).unwrap_or_default(),
            }))
        });

        job.post(|mail| post(mail, SyncMsg::Read(found)));
    });
}

pub fn fetch(hub: &Arc<Hub>) -> Result<(), HubError> {
    run(hub, Operation::GitFetch, Exclusive::fetch_upstream)
}

pub fn pull(hub: &Arc<Hub>) -> Result<(), HubError> {
    run(hub, Operation::GitPull, Exclusive::fast_forward)
}

fn run(
    hub: &Arc<Hub>,
    name: Operation,
    job: fn(&Exclusive, &Path) -> Result<(), Stop>,
) -> Result<(), HubError> {
    let dir = local_dir(hub).ok_or(HubError::NoLocalFlake)?;

    hub.spawn_exclusive(name, move |run| {
        let outcome = match job(run, &dir) {
            Ok(()) => Outcome::Succeeded,
            Err(Stop::Cancelled) => Outcome::Cancelled,
            Err(Stop::Because(reason)) => {
                run.console().error(reason.clone());
                post(run.mail(), SyncMsg::Stopped(reason));
                Outcome::Failed
            }
        };

        load(run.hub());
        outcome
    })
}

fn post(mail: &Mailboxes, message: SyncMsg) {
    mail.generations.post(GenerationsMsg::Git(message));
}

fn local_dir(hub: &Hub) -> Option<PathBuf> {
    let target = hub.target()?;
    target.local_dir()
}

fn followed(repository: Repository<'_>) -> Result<(String, Upstream), Stop> {
    let checkout = repository
        .checkout()
        .map_err(|error| Stop::Because(error.to_string()))?;

    match checkout.head {
        Head::Branch {
            name,
            upstream: Some(upstream),
        } => Ok((name, upstream)),
        Head::Branch {
            name,
            upstream: None,
        } => Err(Stop::Because(format!("{name} follows no remote branch."))),
        Head::Detached => Err(Stop::Because("No branch is checked out.".to_owned())),
    }
}

fn refusal(files: &[String]) -> String {
    if files.is_empty() {
        return "Git did not pull. The Console shows why.".to_owned();
    }

    let mut named = files
        .iter()
        .take(FILES_NAMED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");

    let more = files.len().saturating_sub(FILES_NAMED);

    if more > 0 {
        named = format!("{named} and {more} more");
    }

    format!(
        "Git did not pull, because the new commits change files with uncommitted changes: {named}. Commit or undo these changes first."
    )
}

#[cfg(test)]
mod tests;
