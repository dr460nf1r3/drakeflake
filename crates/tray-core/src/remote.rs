//! New commits on the git remote of each flake, with `remote = true` in the tray settings.

use core::time::Duration;
use std::collections::BTreeSet;
use std::env::var_os;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use drakeflake_config::{Config, TargetName};
use drakeflake_exec::{Captured, Context, Invocation};
use drakeflake_file::{Checkout, Distance, Head, Upstream, remote_of};
use drakeflake_flake::Nix;

use crate::pulls::Ask;
use crate::run::daily::Checked;

const FETCH_TIMEOUT: Duration = Duration::from_mins(1);
const PROBE_TIMEOUT: Duration = Duration::from_secs(20);
const SSH_VAR: &str = "GIT_SSH_COMMAND";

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
    Checkout::read(exec, dir)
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

    let Some(remote) = remote_of(exec, dir, &branch) else {
        return false;
    };

    let before = upstream_commit(exec, dir);
    fetch(exec, dir, &remote);
    upstream_commit(exec, dir) != before
}

fn fetch(exec: &Context, dir: &Path, remote: &str) {
    let args = [
        "-c",
        "credential.interactive=false",
        // Nobody watches this run, so no hook of the repository starts.
        "-c",
        "core.hooksPath=/dev/null",
        "fetch",
        "--quiet",
        "--no-recurse-submodules",
        "--",
        remote,
    ];

    // The runner logs a failure itself.
    let fetched = exec.run(
        Invocation::new("git", args, FETCH_TIMEOUT)
            .cwd(Some(dir))
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ASKPASS", "")
            .env("SSH_ASKPASS", "")
            .env("SSH_ASKPASS_REQUIRE", "never")
            .env(SSH_VAR, ssh_command(exec, dir)),
    );

    if fetched.is_ok_and(|fetched| fetched.success()) {
        drakeflake_log::debug!("fetched {remote} in {}", dir.display());
    }
}

/// The variable replaces `core.sshCommand`, which can name the key of this repository.
fn ssh_command(exec: &Context, dir: &Path) -> OsString {
    let mut command = var_os(SSH_VAR)
        .or_else(|| git(exec, dir, &["config", "--get", "core.sshCommand"]).map(OsString::from))
        .unwrap_or_else(|| "ssh".into());

    command.push(" -oBatchMode=yes");
    command
}

fn upstream_commit(exec: &Context, dir: &Path) -> Option<String> {
    git(
        exec,
        dir,
        &["rev-parse", "--verify", "--quiet", "@{upstream}"],
    )
}

fn git(exec: &Context, dir: &Path, args: &[&str]) -> Option<String> {
    let args = [OsStr::new("-C"), dir.as_os_str()]
        .into_iter()
        .chain(args.iter().map(OsStr::new));

    exec.probe("git", args, PROBE_TIMEOUT)
        .ok()
        .filter(Captured::success)
        .map(|found| found.stdout().trim().to_owned())
}

#[cfg(test)]
mod tests;
