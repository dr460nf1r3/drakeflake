use core::time::Duration;
use std::path::{Path, PathBuf};

use crate::context::Context;
use crate::process::{Captured, Invocation};

const TIMEOUT: Duration = Duration::from_secs(20);

/// Runs git in a throwaway repository, with an author that needs no settings.
pub fn run_git(dir: &Path, args: &[&str]) {
    let author = [
        "-c",
        "user.name=T",
        "-c",
        "user.email=t@example.com",
        "-c",
        "commit.gpgsign=false",
    ];

    let done = Context::system().run(
        Invocation::new(
            "git",
            author.into_iter().chain(args.iter().copied()),
            TIMEOUT,
        )
        .cwd(Some(dir)),
    );

    assert!(done.is_ok_and(|done| Captured::success(&done)), "{args:?}");
}

/// Commits `file` with `text` as its content and as the subject.
pub fn commit(dir: &Path, file: &str, text: &str) {
    assert!(std::fs::write(dir.join(file), text).is_ok(), "{file}");
    run_git(dir, &["add", "-A"]);
    run_git(dir, &["commit", "-q", "-m", text]);
}

/// A repository and its clone in `dir`, which follows it. Both have `flake.nix` in the folder `nix`.
#[must_use = "the folders are only needed for a test"]
pub fn clone_in(dir: &Path) -> (PathBuf, PathBuf) {
    let theirs = dir.join("theirs");
    let made = std::fs::create_dir_all(theirs.join("nix"));
    assert!(made.is_ok(), "{made:?}");

    run_git(&theirs, &["init", "-q", "-b", "main"]);
    commit(&theirs, "nix/flake.nix", "first");
    run_git(dir, &["clone", "-q", "theirs", "mine"]);

    (theirs, dir.join("mine/nix"))
}
