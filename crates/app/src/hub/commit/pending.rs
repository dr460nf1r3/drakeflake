use std::path::{Path, PathBuf};
use std::sync::Mutex;

use drakeflake_file::resolve_existing;
use drakeflake_plan::WritePlan;

use super::repo::{head_text, is_tracked};
use crate::hub::operations::Exclusive;
use crate::hub::{CacheRoot, lock, state_file};

const ADDED: &str = "added-files.json";

/// A file of the user with a setting that moved there, before the move is committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFile {
    pub path: PathBuf,
    pub before: String,
    pub after: String,
}

/// Without these files a commit would hold only the generated half of a move, or name a secret file
/// that it does not contain.
#[derive(Debug)]
pub struct PendingFiles {
    moved: Mutex<Vec<PendingFile>>,
    added: Mutex<AddedFiles>,
}

/// The new files the user added to git in the app, also before a restart.
#[derive(Debug)]
struct AddedFiles(Option<PathBuf>);

impl AddedFiles {
    fn read(&self) -> Vec<PathBuf> {
        self.0.as_deref().map(state_file::read).unwrap_or_default()
    }

    fn add(&self, file: PathBuf) {
        self.update(|files| {
            if !files.contains(&file) {
                files.push(file);
            }
        });
    }

    fn forget(&self, paths: &[PathBuf]) {
        if self.read().iter().any(|file| paths.contains(file)) {
            self.update(|files| files.retain(|file| !paths.contains(file)));
        }
    }

    fn update(&self, edit: impl FnOnce(&mut Vec<PathBuf>)) {
        if let Some(path) = &self.0 {
            state_file::update(path, edit);
        }
    }
}

impl PendingFiles {
    pub fn for_hub(caches: &CacheRoot) -> Self {
        Self {
            moved: Mutex::default(),
            added: Mutex::new(AddedFiles(state_file::locate(caches, ADDED))),
        }
    }

    /// Taking a move back is another write, which cancels the first one out.
    pub fn add(&self, mut file: PendingFile) {
        let mut files = lock(&self.moved);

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

    pub fn add_new(&self, file: &Path) {
        // `resolve_existing` ends an existing file with a slash.
        lock(&self.added).add(resolve_existing(file).components().collect());
    }

    pub fn forget(&self, paths: &[PathBuf]) {
        lock(&self.moved).retain(|file| !paths.contains(&file.path));
        lock(&self.added).forget(paths);
    }

    /// Whether a commit of `path` takes no other work of the user with it.
    pub fn holds_only_ours(&self, run: &Exclusive, dir: &Path, path: &Path) -> bool {
        let known = lock(&self.moved)
            .iter()
            .find(|file| file.path == path)
            .cloned();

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
        let known = lock(&self.moved).clone();

        let context = run.nix().context();
        let added = lock(&self.added).read();

        // The user may have edited, committed or unstaged them since.
        let (mut ready, gone): (Vec<PathBuf>, Vec<PathBuf>) = added
            .into_iter()
            .filter(|file| file.starts_with(&root))
            .partition(|file| {
                file.is_file()
                    && is_tracked(context, dir, file)
                    && head_text(context, dir, file).is_none()
            });

        // git answers nothing after a cancel, which looks like a file that left it.
        if !run.is_cancelled() {
            self.forget(&gone);
        }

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
