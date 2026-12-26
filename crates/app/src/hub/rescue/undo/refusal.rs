use core::fmt;

use drakeflake_git::{RepositoryError, Revision};

use crate::hub::changeset::FileError;

const NAMED: usize = 5;
const SHORT_HASH: usize = 7;

/// Why nothing is undone.
#[derive(Debug)]
pub enum Refusal {
    NotLocal,
    Repository(RepositoryError),
    /// Git did not answer.
    Silent,
    Unfinished,
    Unknown(String),
    First(String),
    Merge(String),
    LeftBehind(String),
    Uncommitted(Vec<String>),
    Staged(Vec<String>),
    Conflict {
        files: Vec<String>,
        later: Vec<Revision>,
    },
    Diff(FileError),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Only a flake in a local folder has commits to undo."),
            Self::Repository(error) => error.fmt(f),
            Self::Silent => f.write_str("Git could not read the repository. The log says why."),
            Self::Unfinished => f.write_str(
                "Git is in the middle of a merge, a rebase or a revert. Finish or abort it in a terminal first.",
            ),
            Self::Unknown(commit) => write!(
                f,
                "Commit {} is no longer in the repository.",
                short(commit)
            ),
            Self::First(commit) => write!(
                f,
                "Commit {} is the first one of the repository, so there is nothing to go back to.",
                short(commit)
            ),
            Self::Merge(commit) => write!(
                f,
                "Commit {} is a merge. Undo it in a terminal.",
                short(commit)
            ),
            Self::LeftBehind(commit) => write!(
                f,
                "Commit {} is not part of the branch that is checked out.",
                short(commit)
            ),
            Self::Uncommitted(files) => write!(
                f,
                "These files have uncommitted changes: {}. Commit or undo these changes first.",
                named(files)
            ),
            Self::Staged(files) => write!(
                f,
                "Changes wait in git for the next commit: {}. Commit or unstage them first.",
                named(files)
            ),
            Self::Conflict { files, later } if later.is_empty() => write!(
                f,
                "The save cannot be undone, because these files changed since: {}. No file was changed.",
                named(files)
            ),
            Self::Conflict { files, later } => {
                let later: Vec<String> = later
                    .iter()
                    .map(|commit| format!("{} \"{}\"", commit.short, commit.subject))
                    .collect();

                write!(
                    f,
                    "The save cannot be undone, because later commits change the same place in {}. No file was changed. Later commits of these files: {}.",
                    named(files),
                    named(&later)
                )
            }
            Self::Diff(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for Refusal {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Repository(error) => Some(error),
            Self::Diff(error) => Some(error),
            Self::NotLocal
            | Self::Silent
            | Self::Unfinished
            | Self::Unknown(_)
            | Self::First(_)
            | Self::Merge(_)
            | Self::LeftBehind(_)
            | Self::Uncommitted(_)
            | Self::Staged(_)
            | Self::Conflict { files: _, later: _ } => None,
        }
    }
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
