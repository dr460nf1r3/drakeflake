use drakeflake_git::{RepositoryError, Revision};
use thiserror::Error;

use crate::hub::changeset::FileError;

const NAMED: usize = 5;
const SHORT_HASH: usize = 7;

/// Why nothing is undone.
#[derive(Debug, Error)]
pub enum Refusal {
    #[error("Only a flake in a local folder has commits to undo.")]
    NotLocal,
    #[error("{0}")]
    Repository(#[source] RepositoryError),
    /// Git did not answer.
    #[error("Git could not read the repository. The log says why.")]
    Silent,
    #[error(
        "Git is in the middle of a merge, a rebase or a revert. Finish or abort it in a terminal first."
    )]
    Unfinished,
    #[error("Commit {} is no longer in the repository.", short(.0))]
    Unknown(String),
    #[error("Commit {} is the first one of the repository, so there is nothing to go back to.", short(.0))]
    First(String),
    #[error("Commit {} is a merge. Undo it in a terminal.", short(.0))]
    Merge(String),
    #[error("Commit {} is not part of the branch that is checked out.", short(.0))]
    LeftBehind(String),
    #[error("These files have uncommitted changes: {}. Commit or undo these changes first.", named(.0))]
    Uncommitted(Vec<String>),
    #[error("Changes wait in git for the next commit: {}. Commit or unstage them first.", named(.0))]
    Staged(Vec<String>),
    #[error("The save cannot be undone, because {}.", conflict(.files, .later))]
    Conflict {
        files: Vec<String>,
        later: Vec<Revision>,
    },
    #[error("{0}")]
    Diff(#[source] FileError),
}

fn conflict(files: &[String], later: &[Revision]) -> String {
    if later.is_empty() {
        return format!(
            "these files changed since: {}. No file was changed",
            named(files)
        );
    }

    let later: Vec<String> = later
        .iter()
        .map(|commit| format!("{} \"{}\"", commit.short, commit.subject))
        .collect();

    format!(
        "later commits change the same place in {}. No file was changed. Later commits of these files: {}",
        named(files),
        named(&later)
    )
}

fn short(commit: &str) -> &str {
    commit.get(..SHORT_HASH).unwrap_or(commit)
}

fn named(names: &[String]) -> String {
    let shown = names
        .iter()
        .take(NAMED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");

    match names.len().saturating_sub(NAMED) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}
