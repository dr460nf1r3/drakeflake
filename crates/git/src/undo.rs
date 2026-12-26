//! What has to be known before a commit is reverted, and after git stopped at a conflict.

use crate::commits::{Commits, Revision};
use crate::repository::Repository;

/// Files and folders in `.git` that say git waits for the end of a revert, a merge or the like.
const UNFINISHED: [&str; 6] = [
    "sequencer",
    "REVERT_HEAD",
    "CHERRY_PICK_HEAD",
    "MERGE_HEAD",
    "rebase-merge",
    "rebase-apply",
];

/// A file with changes that are in no commit. Its name is relative to the top of the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncommitted {
    pub file: String,
    /// Also for a new file that git was only told about, as `git revert` refuses to run beside one.
    pub staged: bool,
}

/// Every file name is relative to the top of the repository.
impl Repository<'_> {
    /// `None` for an unknown commit.
    #[must_use = "only counts the parents"]
    pub fn parents_of(self, commit: &str) -> Option<usize> {
        let line = self.ask(["rev-list", "--parents", "--max-count=1", commit, "--"])?;
        line.split_whitespace().count().checked_sub(1)
    }

    /// The files that a commit with one parent changed.
    #[must_use = "only lists files"]
    pub fn files_of(self, commit: &str) -> Option<Vec<String>> {
        self.names(&[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "--no-renames",
            "--no-relative",
            "-r",
            "-z",
            commit,
        ])
    }

    /// The text of `file` at a commit, empty when it has no such file.
    #[must_use = "only reads the committed file"]
    pub fn text_at(self, commit: &str, file: &str) -> String {
        self.ask(["show", &format!("{commit}:{file}")])
            .unwrap_or_default()
    }

    /// The message of a commit without its first paragraph.
    #[must_use = "only reads the message"]
    pub fn body_of(self, commit: &str) -> Option<String> {
        self.ask([
            "show",
            "--no-patch",
            "--no-show-signature",
            "--format=%b",
            commit,
            "--",
        ])
        .map(|body| body.trim().to_owned())
    }

    /// Untracked files count as well. `None` when git does not answer.
    #[must_use = "only reads the state"]
    pub fn uncommitted(self) -> Option<Vec<Uncommitted>> {
        let status = self.ask([
            "status",
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
            "-z",
        ])?;

        let found = status.split('\0').filter_map(|line| {
            Some(Uncommitted {
                file: line.get(3..)?.to_owned(),
                staged: line.starts_with(" A") || !line.starts_with([' ', '?']),
            })
        });

        Some(found.collect())
    }

    /// Git waits for the end of a revert, a merge or the like. `None` when git does not answer.
    #[must_use = "only looks for files"]
    pub fn is_unfinished(self) -> Option<bool> {
        let args = UNFINISHED.iter().flat_map(|name| ["--git-path", name]);
        let paths = self.ask(core::iter::once("rev-parse").chain(args))?;
        Some(paths.lines().any(|path| self.dir.join(path).exists()))
    }

    #[must_use = "only lists files"]
    pub fn conflicts(self) -> Vec<String> {
        self.names(&[
            "diff",
            "--name-only",
            "--diff-filter=U",
            "--no-relative",
            "-z",
        ])
        .unwrap_or_default()
    }

    /// The commits after `commit` that changed one of `files`.
    #[must_use = "only lists commits"]
    pub fn later_changes(self, commit: &str, files: &[String]) -> Vec<Revision> {
        self.commits(Commits::Changing {
            since: commit,
            files,
        })
        .unwrap_or_default()
    }

    /// The hashes of the commits after `commit`, the oldest first.
    #[must_use = "only lists commits"]
    pub fn hashes_since(self, commit: &str) -> Option<Vec<String>> {
        let listed = self.ask(["rev-list", "--reverse", &format!("{commit}..HEAD"), "--"])?;
        Some(listed.lines().map(str::to_owned).collect())
    }

    fn names(self, args: &[&str]) -> Option<Vec<String>> {
        let listed = self.ask(args)?;

        Some(listed.split_terminator('\0').map(str::to_owned).collect())
    }
}

#[cfg(test)]
mod tests;
