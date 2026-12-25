//! New commits on the git remote of each flake, with `remote = true` in the tray settings.

use std::collections::BTreeSet;
use std::path::Path;

use drakeflake_config::{Config, TargetName};
use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use drakeflake_git::{Checkout, Distance, Head, Repository, Upstream};

use crate::pulls::Ask;
use crate::run::daily::Checked;

const UPSTREAM: &str = "@{upstream}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Behind {
    /// `None` with a single target.
    pub target: Option<String>,
    pub upstream: String,
    pub commits: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Remote(pub(crate) Vec<Behind>);

impl Behind {
    #[must_use = "this only builds the line"]
    pub fn note(&self) -> String {
        let commits = match self.commits {
            1 => format!("1 new commit on {}", self.upstream),
            count => format!("{count} new commits on {}", self.upstream),
        };

        match &self.target {
            Some(target) => format!("{target}: {commits}"),
            None => commits,
        }
    }
}

pub fn check_remote(nix: &Nix, config: &Config, ask: Ask) -> Checked<Remote> {
    let exec = nix.context();
    let mut all: Checked<Remote> = Checked::default();
    let mut news = Vec::new();
    let mut seen = BTreeSet::new();

    for (name, target) in config.targets.for_tray() {
        let Some(dir) = drakeflake_flake::local_flake_dir(&target.nix.flake_path)
            .filter(|dir| seen.insert(dir.clone()))
        else {
            continue;
        };

        let moved = ask == Ask::WhenDue && {
            all.tried = true;
            fetch_moves_upstream(exec, &dir)
        };

        let Some(behind) = behind(exec, &dir, name) else {
            continue;
        };

        if moved {
            news.push(behind.note());
        }

        all.state.0.push(behind);
    }

    if !news.is_empty() {
        all.news = Some((
            "Your flake has new commits".to_owned(),
            format!(
                "{}. Open DrakeFlake → History to pull them.",
                news.join(", ")
            ),
        ));
    }

    all
}

fn behind(exec: &Context, dir: &Path, name: Option<&TargetName>) -> Option<Behind> {
    let Head::Branch {
        name: _,
        upstream:
            Some(Upstream {
                name: upstream,
                distance:
                    Some(Distance {
                        ahead: _,
                        behind: commits @ 1..,
                    }),
            }),
    } = read(exec, dir)?.head
    else {
        return None;
    };

    Some(Behind {
        target: name.map(ToString::to_string),
        upstream,
        commits,
    })
}

fn read(exec: &Context, dir: &Path) -> Option<Checkout> {
    Repository::at(exec, dir)
        .checkout()
        .inspect_err(|error| {
            drakeflake_log::debug!("no git remote for {}: {error}", dir.display());
        })
        .ok()
}

/// Whether the upstream branch points to another commit than before, so each commit is news once.
fn fetch_moves_upstream(exec: &Context, dir: &Path) -> bool {
    let Some(Checkout {
        head: Head::Branch {
            name: branch,
            upstream: Some(_),
        },
        changed: _,
        fetched: _,
        folder: _,
    }) = read(exec, dir)
    else {
        return false;
    };

    let repository = Repository::at(exec, dir);

    let Some(remote) = repository.remote_of(&branch) else {
        return false;
    };

    let before = repository.commit(UPSTREAM);

    // The runner logs a failure itself.
    if drakeflake_request::fetch(exec, dir, &remote).is_ok() {
        drakeflake_log::debug!("fetched {remote} in {}", dir.display());
    }

    repository.commit(UPSTREAM) != before
}

#[cfg(test)]
mod tests;
