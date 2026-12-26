use std::path::PathBuf;

use drakeflake_exec::testing::{commit, run_git};

use super::*;
use crate::hub::test_support::{console_lines, hub_with, local_target, system_until_finished};

/// A flake in a folder of its repository.
struct Flake {
    root: tempfile::TempDir,
    dir: PathBuf,
}

impl Flake {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("nix");
        std::fs::create_dir_all(&dir).unwrap();
        run_git(root.path(), &["init", "-q", "-b", "main"]);
        run_git(&dir, &["config", "commit.gpgsign", "false"]);
        commit(&dir, "a.nix", "first\n");
        commit(&dir, "b.nix", "first\n");
        Self { root, dir }
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.dir.join(file), text).unwrap();
    }

    fn text(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join(file)).unwrap()
    }

    fn save(&self, file: &str, text: &str) -> String {
        commit(&self.dir, file, text);
        self.commit("HEAD")
    }

    fn commit(&self, name: &str) -> String {
        self.ask(|repository| repository.commit(name)).unwrap()
    }

    fn ask<T>(&self, question: impl FnOnce(Repository<'_>) -> T) -> T {
        question(Repository::at(&Context::system(), &self.dir))
    }

    fn uncommitted(&self) -> Option<Vec<drakeflake_git::Uncommitted>> {
        Repository::at(&Context::system(), &self.dir).uncommitted()
    }

    fn is_unfinished(&self) -> Option<bool> {
        Repository::at(&Context::system(), &self.dir).is_unfinished()
    }

    /// The newest first.
    fn subjects(&self) -> Vec<String> {
        let found = self.ask(|repository| repository.commits(drakeflake_git::Commits::OfFolder));
        found
            .unwrap()
            .into_iter()
            .map(|commit| commit.subject)
            .collect()
    }

    fn undo(&self, commits: &[String]) -> (Exclusive, String) {
        let target = local_target(&self.dir);
        let run = Exclusive::detached(&hub_with(Some(target.clone())));
        let context = Context::system();

        let done = check(Repository::at(&context, &self.dir), commits)
            .map_err(|refusal| because(&refusal))
            .and_then(|files| run.undo(&target, &self.dir, commits, &files));

        let reason = match done {
            Ok(()) => "done".to_owned(),
            Err(Stop::Cancelled) => "cancelled".to_owned(),
            Err(Stop::Because(reason)) => reason,
        };

        (run, reason)
    }

    fn assert_untouched(&self, head: &str) {
        assert_eq!(self.commit("HEAD"), head);
        assert_eq!(self.uncommitted().unwrap(), []);
        assert_eq!(self.is_unfinished(), Some(false));
    }
}

fn start(system: &Path) -> OlderStart {
    OlderStart {
        generation: 41,
        system: system.to_path_buf(),
        default_generation: 42,
        default_system: "/nix/store/new".into(),
    }
}

#[test]
fn an_undo_is_a_new_commit_and_the_save_stays_in_the_log() {
    let flake = Flake::new();
    let save = flake.save("a.nix", "second\n");
    flake.save("b.nix", "later\n");
    flake.write("notes", "mine");

    let (run, reason) = flake.undo(core::slice::from_ref(&save));

    assert_eq!(reason, "done");
    assert_eq!(flake.text("a.nix"), "first\n");
    assert_eq!(flake.text("b.nix"), "later\n");
    assert_eq!(flake.text("notes"), "mine");
    assert_eq!(
        flake.subjects(),
        ["Revert \"second\"", "later", "second", "first", "first"]
    );

    let file = SaveFile::for_hub(run.hub().caches()).unwrap();
    assert_eq!(
        file.of(&flake.dir, "box"),
        [Save {
            flake: flake.dir.clone(),
            host: "box".to_owned(),
            commit: flake.commit("HEAD"),
            system: None,
            undoes: Some(save),
        }]
    );
}

#[test]
fn several_saves_get_one_commit_each() {
    let flake = Flake::new();
    let second = flake.save("a.nix", "second\n");
    let third = flake.save("a.nix", "third\n");
    let fourth = flake.save("new.nix", "fourth\n");
    let before = flake.commit("HEAD");

    let (run, reason) = flake.undo(&[fourth.clone(), third.clone(), second.clone()]);

    assert_eq!(reason, "done");
    assert_eq!(flake.text("a.nix"), "first\n");
    assert!(!flake.dir.join("new.nix").exists());

    let undone: Vec<_> = SaveFile::for_hub(run.hub().caches())
        .unwrap()
        .of(&flake.dir, "box")
        .into_iter()
        .map(|save| (save.commit, save.undoes.unwrap()))
        .collect();

    let commits = flake
        .ask(|repository| repository.hashes_since(&before))
        .unwrap();

    assert_eq!(
        undone,
        commits
            .into_iter()
            .zip([fourth, third, second])
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_conflict_leaves_everything_as_it_was_and_names_the_later_commits() {
    let flake = Flake::new();
    let second = flake.save("a.nix", "second\n");
    let third = flake.save("a.nix", "third\n");
    let fourth = flake.save("b.nix", "fourth\n");

    // The first revert works, and the second one stops.
    for commits in [vec![second.clone()], vec![fourth.clone(), second]] {
        let (_, reason) = flake.undo(&commits);

        assert!(
            reason.starts_with(
                "The save cannot be undone, because later commits change the same place in nix/a.nix. No file was changed."
            ),
            "{reason}"
        );
        assert!(reason.ends_with(" \"third\"."), "{reason}");
        assert!(reason.contains(third.get(..7).unwrap()), "{reason}");
        assert_eq!(flake.text("a.nix"), "third\n");
        flake.assert_untouched(&fourth);
    }
}

#[test]
fn a_commit_that_cannot_be_signed_leaves_nothing_behind() {
    let flake = Flake::new();
    let second = flake.save("a.nix", "second\n");
    let third = flake.save("new.nix", "third\n");
    run_git(&flake.dir, &["rm", "-q", "b.nix"]);
    run_git(&flake.dir, &["commit", "-qm", "fourth"]);
    let fourth = flake.commit("HEAD");
    for (key, value) in [("commit.gpgsign", "true"), ("gpg.program", "false")] {
        run_git(&flake.dir, &["config", key, value]);
    }

    for commits in [vec![fourth.clone()], vec![fourth.clone(), third, second]] {
        let (_, reason) = flake.undo(&commits);

        assert_eq!(
            reason,
            "Git did not undo the save, and no file was changed. The Console says why."
        );
        flake.assert_untouched(&fourth);
    }
}

#[test]
fn uncommitted_work_is_never_touched() {
    let flake = Flake::new();
    let save = flake.save("a.nix", "second\n");
    flake.write("a.nix", "mine\n");

    assert_eq!(
        flake.undo(core::slice::from_ref(&save)).1,
        "These files have uncommitted changes: nix/a.nix. Commit or undo these changes first."
    );
    assert_eq!(flake.text("a.nix"), "mine\n");
    assert_eq!(flake.commit("HEAD"), save);

    flake.write("a.nix", "second\n");
    flake.write("c.nix", "new\n");
    run_git(&flake.dir, &["add", "c.nix"]);

    assert_eq!(
        flake.undo(core::slice::from_ref(&save)).1,
        "Changes wait in git for the next commit: nix/c.nix. Commit or unstage them first."
    );
}

/// As the app does for a new file, when it does not commit by itself.
#[test]
fn a_new_file_that_git_was_told_about_is_named() {
    let flake = Flake::new();
    let save = flake.save("a.nix", "second\n");
    flake.write("c.nix", "new\n");
    run_git(&flake.dir, &["add", "--intent-to-add", "c.nix"]);

    let (_, reason) = flake.undo(core::slice::from_ref(&save));
    assert!(reason.contains("nix/c.nix"), "{reason}");
    assert_eq!(flake.commit("HEAD"), save);
}

/// The undo would write the file that the save removed.
#[test]
fn a_new_file_in_the_place_of_a_removed_one_is_kept() {
    let flake = Flake::new();
    run_git(&flake.dir, &["rm", "-q", "a.nix"]);
    run_git(&flake.dir, &["commit", "-qm", "gone"]);
    flake.write("a.nix", "mine\n");

    let (_, reason) = flake.undo(&[flake.commit("HEAD")]);
    assert!(
        reason.contains("uncommitted changes: nix/a.nix"),
        "{reason}"
    );
    assert_eq!(flake.text("a.nix"), "mine\n");
}

#[test]
fn commits_that_cannot_be_undone_are_refused() {
    let flake = Flake::new();
    let first = flake.ask(|repository| repository.commit("HEAD^")).unwrap();
    run_git(&flake.dir, &["switch", "-qc", "other"]);
    let other = flake.save("c.nix", "other\n");
    run_git(&flake.dir, &["switch", "-q", "main"]);
    flake.save("b.nix", "second\n");

    let refused = |commit: &str| flake.undo(&[commit.to_owned()]).1;
    assert!(refused(&first).contains("is the first one"));
    assert!(refused(&other).contains("is not part of the branch"));
    assert!(refused("0123456789abcdef").contains("Commit 0123456 is no longer"));
    assert!(refused("--abort").contains("is no longer"));

    run_git(&flake.dir, &["merge", "-q", "--no-edit", "other"]);
    assert!(refused(&flake.commit("HEAD")).contains("is a merge"));

    std::fs::remove_dir_all(flake.root.path().join(".git")).unwrap();
    assert_eq!(refused(&other), "The folder is in no git repository.");
}

#[test]
fn a_revert_of_the_user_is_not_aborted() {
    let flake = Flake::new();
    let second = flake.save("a.nix", "second\n");
    let third = flake.save("a.nix", "third\n");
    let context = Context::system();
    let theirs = context.command(
        "git",
        [
            arg("-C"),
            arg(&flake.dir),
            arg("revert"),
            arg("--no-edit"),
            arg(&second),
        ],
        ABORT_TIMEOUT,
    );

    assert!(theirs.is_ok_and(|done| !done.success()));

    assert!(
        flake
            .undo(&[third])
            .1
            .starts_with("Git is in the middle of")
    );

    assert_eq!(flake.is_unfinished(), Some(true));
}

#[test]
fn the_review_shows_what_all_of_the_undone_saves_changed() {
    let flake = Flake::new();
    let second = flake.save("a.nix", "second\n");
    let third = flake.save("a.nix", "third\n");
    let fourth = flake.save("b.nix", "fourth\n");
    let commits = [fourth, third, second];

    let review = files_changed(&Context::system(), &flake.dir, &commits).unwrap();
    let files: Vec<_> = review
        .files
        .iter()
        .map(|change| {
            (
                change.file.as_str(),
                change.before.as_str(),
                change.after.as_str(),
            )
        })
        .collect();

    assert_eq!(
        files,
        [
            ("nix/a.nix", "third\n", "first\n"),
            ("nix/b.nix", "fourth\n", "first\n")
        ]
    );
    assert!(review.files[0].diff.contains("-third\n+first"));
    assert_eq!(review.commits, commits);
}

#[test]
fn nothing_is_activated_for_a_default_that_is_right_or_only_recorded() {
    let flake = Flake::new();
    let target = local_target(&flake.dir);
    let run = Exclusive::detached(&hub_with(Some(target.clone())));
    let root = flake.root.path();

    let start = start(&root.join("nix"));
    assert!(run.keep(root, &target, &start).is_ok());
    let log = console_lines(run.hub());
    assert!(log[0].contains("is only recorded"), "{log:?}");

    std::fs::create_dir_all(root.join("nix/var/nix/profiles")).unwrap();
    std::os::unix::fs::symlink(root.join("nix"), system_profile(root)).unwrap();
    assert!(run.keep(root, &target, &start).is_ok());
    assert_eq!(console_lines(run.hub()), [""; 0]);
}

#[test]
fn a_refused_undo_asks_for_no_password_and_tells_the_page() {
    let flake = Flake::new();
    let save = flake.save("a.nix", "second\n");
    flake.write("a.nix", "mine\n");
    let hub = hub_with(Some(local_target(&flake.dir)));

    super::start(&hub, start(flake.root.path()), vec![save]).unwrap();
    system_until_finished(&hub);

    assert!(matches!(
        hub.mail().rescue.take().as_slice(),
        [RescueMsg::Undone(Err(reason))] if reason.contains("uncommitted changes")
    ));
}
