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

            if is_untouched(run, dir, &file) {
                ready.push(file.path);
            } else {
                self.forget(&[file.path]);
            }
        }

        ready
    }
}

fn is_untouched(run: &Exclusive, dir: &Path, file: &PendingFile) -> bool {
    let now = std::fs::read_to_string(&file.path).ok();
    let committed = head_text(run.nix().context(), dir, &file.path);

    if now == committed {
        return false;
    }

    let untouched = now.as_ref() == Some(&file.after) && committed.as_ref() == Some(&file.before);

    if !untouched {
        run.console().warn(format!(
            "{} has other changes than the setting that was moved there, so the automatic commit leaves it out. Commit it yourself.",
            file.path.strip_prefix(resolve_existing(dir)).unwrap_or(&file.path).display()
        ));
    }

    untouched
}
