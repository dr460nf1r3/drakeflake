use core::time::Duration;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, ExecError, Invocation, SHORT_TIMEOUT};

use crate::error::RepositoryError;

const TIMEOUT: Duration = Duration::from_secs(20);

/// A folder that may be in a git repository.
#[derive(Debug, Clone, Copy)]
pub struct Repository<'a> {
    exec: &'a Context,
    pub(crate) dir: &'a Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    NotARepository,
    Tracked,
    Untracked,
    Unknown,
    /// Git refuses to read a repository it distrusts, so whether the file is tracked is unknown.
    Refused,
}

impl<'a> Repository<'a> {
    #[must_use = "nothing is asked yet"]
    pub const fn at(exec: &'a Context, dir: &'a Path) -> Self {
        Self { exec, dir }
    }

    /// Fails outside of a work tree.
    pub fn check(self) -> Result<(), RepositoryError> {
        let answer = self
            .read(["rev-parse", "--is-inside-work-tree"])
            .inspect_err(|error| {
                log::warn!("cannot check git state of {}: {error}", self.dir.display());
            })?;

        self.inside_work_tree(answer).map(|_answer| ())
    }

    /// Passes on an answer that starts with a yes to `--is-inside-work-tree`.
    pub(crate) fn inside_work_tree(self, answer: Captured) -> Result<Captured, RepositoryError> {
        let reason = answer.stderr();

        match answer.stdout().lines().next().map(str::trim) {
            Some("true") => Ok(answer),
            // Inside `.git` itself: there is no work tree to track a file in.
            Some("false") => Err(RepositoryError::NoRepository),
            _ if reason.contains("dubious ownership") => {
                log::warn!("git refuses {}: dubious ownership", self.dir.display());
                Err(RepositoryError::Refused(answer))
            }
            _ if reason.contains("not a git repository") => Err(RepositoryError::NoRepository),
            // Anything else must not be reported as no repository, or git init would run on it.
            _ => {
                log::warn!("git did not answer as expected: {}", reason.trim());
                Err(RepositoryError::Git(answer))
            }
        }
    }

    /// Staged counts as tracked. `file` is relative to the folder.
    pub fn tracks(self, file: &OsStr) -> Result<bool, ExecError> {
        let args = ["--literal-pathspecs", "ls-files", "--error-unmatch", "--"]
            .into_iter()
            .map(OsStr::new)
            .chain([file]);

        self.run(args, TIMEOUT).map(|listed| listed.success())
    }

    /// Relative to the folder. A deleted file is listed until the next commit.
    #[must_use = "only lists files"]
    pub fn tracked_files(self) -> Option<Vec<PathBuf>> {
        self.files(&["ls-files", "-z", "--cached"], SHORT_TIMEOUT)
    }

    /// Tracked and new files, relative to the folder.
    #[must_use = "only lists files"]
    pub fn unignored_files(self, extension: Option<&str>) -> Option<Vec<PathBuf>> {
        let pattern =
            extension.map_or_else(|| "*".to_owned(), |extension| format!("*.{extension}"));

        let args = [
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
            "--",
            &pattern,
        ];

        self.files(&args, TIMEOUT)
    }

    /// The content of all uncommitted changes to tracked files.
    #[must_use = "only reads the changes"]
    pub fn tracked_changes(self) -> Option<String> {
        let args = [
            "diff",
            "--no-ext-diff",
            // A textconv filter can decrypt secrets.
            "--no-textconv",
            "--no-color",
            "--binary",
            "HEAD",
        ];

        self.answer(args, SHORT_TIMEOUT).map(Captured::into_stdout)
    }

    #[must_use = "only reads the state"]
    pub fn has_tracked_changes(self) -> Option<bool> {
        self.ask(["status", "--porcelain", "--untracked-files=no"])
            .map(|changes| !changes.trim().is_empty())
    }

    /// Files that the new commits of the upstream change and that have uncommitted changes.
    #[must_use = "only compares the files"]
    pub fn changed_on_both(self) -> Vec<String> {
        let theirs = [
            "diff",
            "--name-only",
            "--no-relative",
            "-z",
            "HEAD",
            "@{upstream}",
        ];

        let ours = [
            "status",
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
            "-z",
        ];

        let theirs = self.ask(theirs).unwrap_or_default();
        let ours = self.ask(ours).unwrap_or_default();
        let theirs: BTreeSet<&str> = theirs.split('\0').collect();

        ours.split('\0')
            .filter_map(|line| line.get(3..))
            .filter(|file| theirs.contains(file))
            .map(str::to_owned)
            .collect()
    }

    /// The text of `file` in the last commit. `file` is relative to the folder.
    #[must_use = "only reads the committed file"]
    pub fn committed_text(self, file: &OsStr) -> Option<String> {
        let mut object = OsString::from("HEAD:./");
        object.push(file);
        self.ask([OsStr::new("show"), &object])
    }

    /// `None` for an empty setting as well.
    #[must_use = "only reads the settings"]
    pub fn setting(self, key: &str) -> Option<String> {
        self.ask(["config", "--get", key])
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    /// The remote the upstream of `branch` is on.
    #[must_use = "only reads the settings"]
    pub fn remote_of(self, branch: &str) -> Option<String> {
        self.setting(&format!("branch.{branch}.remote"))
    }

    pub(crate) fn ask(self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Option<String> {
        self.answer(args, TIMEOUT).map(Captured::into_stdout)
    }

    pub(crate) fn read(
        self,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    ) -> Result<Captured, RepositoryError> {
        self.run(args, TIMEOUT).map_err(RepositoryError::Run)
    }

    fn files(self, args: &[&str], timeout: Duration) -> Option<Vec<PathBuf>> {
        let listed = self.answer(args, timeout)?;

        Some(
            listed
                .stdout_bytes()
                .split(|byte| *byte == 0)
                .filter(|name| !name.is_empty())
                .map(|name| PathBuf::from(OsStr::from_bytes(name)))
                .collect(),
        )
    }

    fn answer(
        self,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
        timeout: Duration,
    ) -> Option<Captured> {
        self.run(args, timeout).ok().filter(Captured::success)
    }

    fn run(
        self,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
        timeout: Duration,
    ) -> Result<Captured, ExecError> {
        let mut full = vec![OsString::from("-C"), self.dir.into()];
        full.extend(args.into_iter().map(|arg| arg.as_ref().to_owned()));

        self.exec.run(
            Invocation::new("git", full, timeout)
                .failure(log::Level::Debug)
                // Some answers are matched by their English text.
                .env("LC_ALL", "C")
                // Else a question can get in the way of git in a terminal.
                .env("GIT_OPTIONAL_LOCKS", "0"),
        )
    }
}

/// Flakes ignore untracked files.
#[must_use = "only inspects the repository"]
pub fn file_state(exec: &Context, file: &Path) -> FileState {
    let (Some(parent), Some(name)) = (file.parent(), file.file_name()) else {
        return FileState::Unknown;
    };

    let repository = Repository::at(exec, parent);

    match repository.check() {
        Ok(()) => {}
        Err(RepositoryError::NoRepository) => return FileState::NotARepository,
        Err(RepositoryError::Refused(_)) => return FileState::Refused,
        Err(RepositoryError::Run(_) | RepositoryError::Git(_)) => return FileState::Unknown,
    }

    match repository.tracks(name) {
        Ok(true) => FileState::Tracked,
        Ok(false) => FileState::Untracked,
        Err(error) => {
            log::warn!(
                "cannot check whether {} is tracked: {error}",
                file.display()
            );
            FileState::Unknown
        }
    }
}

#[cfg(test)]
mod tests;
