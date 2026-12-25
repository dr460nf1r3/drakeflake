use core::time::Duration;
use std::env::var_os;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use drakeflake_exec::{Captured, Context, Invocation};

use crate::error::{RequestError, answered};

const LIST_TIMEOUT: Duration = Duration::from_secs(40);
const FETCH_TIMEOUT: Duration = Duration::from_mins(1);
const PROBE_TIMEOUT: Duration = Duration::from_secs(20);
const SSH_VAR: &str = "GIT_SSH_COMMAND";

/// A branch, tag or other name of a remote repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub name: String,
    pub commit: String,
}

/// The references of the repository at `address` that match one of `patterns`.
pub fn references(
    exec: &Context,
    address: &str,
    patterns: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<Vec<Reference>, RequestError> {
    let mut args: Vec<OsString> = ["ls-remote", "--", address].map(OsString::from).into();
    args.extend(
        patterns
            .into_iter()
            .map(|pattern| pattern.as_ref().to_owned()),
    );

    let mut listing = unattended(args, LIST_TIMEOUT);

    if !address.starts_with("http") {
        listing = listing.env(SSH_VAR, ssh_command(exec, None, var_os(SSH_VAR)));
    }

    let captured = answered(exec.run(listing), "git ls-remote failed")?;

    Ok(captured
        .stdout()
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(commit, name)| Reference {
            name: name.to_owned(),
            commit: commit.to_owned(),
        })
        .collect())
}

/// Fetches the remote with this name of the repository in `dir`.
pub fn fetch(exec: &Context, dir: &Path, remote: &str) -> Result<(), RequestError> {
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

    let fetching = unattended(args, FETCH_TIMEOUT)
        .cwd(Some(dir))
        .env(SSH_VAR, ssh_command(exec, Some(dir), var_os(SSH_VAR)));

    answered(exec.run(fetching), "git fetch failed").map(|_captured| ())
}

/// No password prompts: a private repository just fails.
fn unattended<'a>(
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    timeout: Duration,
) -> Invocation<'a> {
    Invocation::new("git", args, timeout)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("SSH_ASKPASS_REQUIRE", "never")
        // The cause of a failure is found by the English text around it.
        .env("LC_ALL", "C")
}

/// The variable replaces `core.sshCommand`, which can name the key of a private repository.
fn ssh_command(exec: &Context, dir: Option<&Path>, chosen: Option<OsString>) -> OsString {
    let configured = || {
        let asked = Invocation::new("git", ["config", "--get", "core.sshCommand"], PROBE_TIMEOUT);

        exec.run(asked.cwd(dir).failure(log::Level::Debug))
            .ok()
            .filter(Captured::success)
            .map(|found| found.stdout().trim().to_owned())
            .filter(|command| !command.is_empty())
            .map(OsString::from)
    };

    let mut command = chosen.or_else(configured).unwrap_or_else(|| "ssh".into());
    command.push(" -oBatchMode=yes");
    command
}

#[cfg(test)]
mod tests;
