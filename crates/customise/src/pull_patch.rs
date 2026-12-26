//! The change of a pull request as a patch.

use drakeflake_exec::Context;
use drakeflake_pulls::{Github, Login, PullReference, PullState};
use drakeflake_state::{Patch, Repo};

use crate::error::PatchError;
use crate::patch::download_patch;

/// A patch that was not used yet, and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundPatch {
    pub patch: Patch,
    pub pull: Option<PatchPull>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchPull {
    pub repo: Repo,
    pub number: u32,
    pub title: String,
    pub state: PullState,
}

impl From<Patch> for FoundPatch {
    fn from(patch: Patch) -> Self {
        Self { patch, pull: None }
    }
}

/// `typed` names a patch file or a pull request.
pub fn find_patch(exec: &Context, login: &Login, typed: &str) -> Result<FoundPatch, PatchError> {
    let Some((repo, number)) = pull_of(typed) else {
        return download_patch(exec, typed).map(FoundPatch::from);
    };

    if repo.is(&Repo::nixpkgs()) {
        return Err(PatchError::Recipe(number));
    }

    let pull = Github::new(exec, login)
        .pull(&repo, number)
        .map_err(PatchError::Pull)?;

    let mut patch = download_patch(
        exec,
        &format!("https://github.com/{repo}/pull/{number}.diff"),
    )?;

    if let Ok(name) = format!("{}-{number}.patch", repo.name()).parse() {
        patch.name = name;
    }

    Ok(FoundPatch {
        patch,
        pull: Some(PatchPull {
            repo,
            number,
            title: pull.title,
            state: pull.state,
        }),
    })
}

/// `None` for the address of a file, which can also be a single commit of a pull request.
fn pull_of(typed: &str) -> Option<(Repo, u32)> {
    let path = typed.trim().split(['?', '#']).next().unwrap_or(typed);

    if [".patch", ".diff"].iter().any(|end| path.ends_with(end)) {
        return None;
    }

    match typed.parse().ok()? {
        PullReference::Address(repo, number) => Some((repo, number)),
        PullReference::Number(number) => Some((Repo::nixpkgs(), number)),
    }
}

#[cfg(test)]
mod tests;
