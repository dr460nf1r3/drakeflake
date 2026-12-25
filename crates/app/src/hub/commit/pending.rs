use std::path::{Path, PathBuf};
use std::sync::Mutex;

use drakeflake_file::resolve_existing;
use drakeflake_plan::WritePlan;

use super::repo::head_text;
use crate::hub::lock;
use crate::hub::operations::Exclusive;

/// A file of the user with a setting that moved there, before the move is committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFile {
    pub path: PathBuf,
    pub before: String,
    pub after: String,
}

/// Without these files a commit would hold only the generated half of a move.
#[derive(Debug, Default)]
pub struct PendingFiles(Mutex<Vec<PendingFile>>);

impl PendingFiles {
    /// Taking a move back is another write, which cancels the first one out.
    pub fn add(&self, mut file: PendingFile) {
        let mut files = lock(&self.0);

        if let Some(index) = files.iter().position(|known| known.path == file.path) {
            let known = files.swap_remove(index);

            if known.after == file.before {
                file.before = known.before;
            }
        }

        if file.before != file.after {
            files.push(file);
        }
    }

    pub fn forget(&self, paths: &[PathBuf]) {
        lock(&self.0).retain(|file| !paths.contains(&file.path));
    }

    /// Whether a commit of `path` takes no other work of the user with it.
    pub fn holds_only_ours(&self, run: &Exclusive, dir: &Path, path: &Path) -> bool {
        let known = lock(&self.0).iter().find(|file| file.path == path).cloned();

        let edited = known.is_some_and(|file| in_git(run, dir, &file) == InGit::Edited);

        if edited {
            run.console().warn(format!(
                "Nothing was committed, because {} has other changes too. Commit the files yourself.",
                shown(dir, path)
            ));
        }

        !edited
    }

    /// The files that the commit of `written` in `dir` takes with it.
    pub(super) fn for_commit(
        &self,
        run: &Exclusive,
        dir: &Path,
        written: &WritePlan,
    ) -> Vec<PathBuf> {
        let root = resolve_existing(dir);
        let known = lock(&self.0).clone();

        let mut ready = Vec::new();

        for file in known {
            if !file.path.starts_with(&root) || written.write.contains_key(&file.path) {
                continue;
            }

            match in_git(run, dir, &file) {
                InGit::Ready => ready.push(file.path),
                InGit::Committed => self.forget(&[file.path]),
                InGit::Edited => {
                    run.console().warn(format!(
                        "{} has other changes than the setting that was moved there, so the automatic commit leaves it out. Commit it yourself.",
                        shown(dir, &file.path)
                    ));
                    self.forget(&[file.path]);
                }
            }
        }

        ready
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InGit {
    Ready,
    Committed,
    Edited,
}

fn in_git(run: &Exclusive, dir: &Path, file: &PendingFile) -> InGit {
    let now = std::fs::read_to_string(&file.path).ok();
    let committed = head_text(run.nix().context(), dir, &file.path);

    if now == committed {
        InGit::Committed
    } else if now.as_ref() == Some(&file.after) && committed.as_ref() == Some(&file.before) {
        InGit::Ready
    } else {
        InGit::Edited
    }
}

fn shown(dir: &Path, path: &Path) -> String {
    path.strip_prefix(resolve_existing(dir))
        .unwrap_or(path)
        .display()
        .to_string()
}
