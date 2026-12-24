//! The branch of the flake and its upstream: fetch it, and fast-forward to it.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_file::{Checkout, CheckoutError, Distance, Head, Upstream, remote_of};

use super::argv::{arg, echo};
use super::operations::{Exclusive, Outcome, Reporting};
use super::revisions::{Revision, git, incoming};
use super::{GenerationsMsg, Hub, HubError};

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
    Repository(Result<Synced, CheckoutError>),
}

#[derive(Debug)]
pub struct Synced {
    pub checkout: Checkout,
    pub incoming: Vec<Revision>,
}

enum Stop {
    Cancelled,
    Because(String),
}

impl Exclusive {
    fn fetch_upstream(&self, dir: &Path) -> Result<(), Stop> {
        let context = self.nix().context();
        let (branch, _) = followed(context, dir)?;

        let remote = remote_of(context, dir, &branch)
            .ok_or_else(|| Stop::Because(format!("Git names no remote for {branch}.")))?;

        self.git(dir, &["fetch", "--", &remote], || {
            format!("Fetching {remote} failed. The Console shows what git said.")
        })
    }

    /// Hooks of the repository run as in a terminal, because Git LFS checks out its files in one.
    fn fast_forward(&self, dir: &Path) -> Result<(), Stop> {
        let context = self.nix().context();
        let (branch, Upstream { name, distance }) = followed(context, dir)?;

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

        self.git(dir, &merge, || refusal(&changed_on_both(context, dir)))?;
        post(self.hub(), SyncMsg::Pulled);
        Ok(())
    }

    fn git(&self, dir: &Path, args: &[&str], failed: impl FnOnce() -> String) -> Result<(), Stop> {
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
    hub.spawn_background("git-sync", |hub, nix| {
        let context = nix.context();

        let found = local_dir(hub).map_or(Followable::NotLocal, |dir| {
            Followable::Repository(Checkout::read(context, &dir).map(|checkout| Synced {
                checkout,
                incoming: incoming(context, &dir).unwrap_or_default(),
            }))
        });

        post(hub, SyncMsg::Read(found));
    });
}

pub fn fetch(hub: &Arc<Hub>) -> Result<(), HubError> {
    run(hub, "git-fetch", Exclusive::fetch_upstream)
}

pub fn pull(hub: &Arc<Hub>) -> Result<(), HubError> {
    run(hub, "git-pull", Exclusive::fast_forward)
}

fn run(
    hub: &Arc<Hub>,
    name: &'static str,
    job: fn(&Exclusive, &Path) -> Result<(), Stop>,
) -> Result<(), HubError> {
    let dir = local_dir(hub).ok_or(HubError::NoLocalFlake)?;

    hub.spawn_exclusive(name, Reporting::Shown, move |run| {
        let outcome = match job(run, &dir) {
            Ok(()) => Outcome::Succeeded,
            Err(Stop::Cancelled) => Outcome::Cancelled,
            Err(Stop::Because(reason)) => {
                run.console().error(reason.clone());
                post(run.hub(), SyncMsg::Stopped(reason));
                Outcome::Failed
            }
        };

        load(run.hub());
        outcome
    })
}

fn post(hub: &Hub, message: SyncMsg) {
    hub.mail.generations.post(GenerationsMsg::Git(message));
}

fn local_dir(hub: &Hub) -> Option<PathBuf> {
    let target = hub.target()?;
    target.local_dir()
}

fn followed(context: &Context, dir: &Path) -> Result<(String, Upstream), Stop> {
    let checkout =
        Checkout::read(context, dir).map_err(|error| Stop::Because(error.to_string()))?;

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

/// Files that the new commits change and that have uncommitted changes.
fn changed_on_both(context: &Context, dir: &Path) -> Vec<String> {
    let theirs = [
        "diff",
        "--name-only",
        "--no-relative",
        "-z",
        "HEAD",
        "@{upstream}",
    ];

    let ours = [
        "--no-optional-locks",
        "status",
        "--porcelain",
        "--no-renames",
        "--untracked-files=all",
        "-z",
    ];

    let theirs = git(context, dir, &theirs).unwrap_or_default();
    let ours = git(context, dir, &ours).unwrap_or_default();
    let theirs: BTreeSet<&str> = theirs.split('\0').collect();

    ours.split('\0')
        .filter_map(|line| line.get(3..))
        .filter(|file| theirs.contains(file))
        .map(str::to_owned)
        .collect()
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
