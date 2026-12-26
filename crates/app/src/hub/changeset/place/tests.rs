use std::os::unix::fs::symlink;
use std::sync::{Arc, Mutex};

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::super::{Affects, ChangeSet, FLAKE_FILE, FileChange, Progress, Project};
use super::*;
use crate::hub::operations::{Exclusive, Outcome};
use crate::hub::test_support::{console_lines, local_target, set_target};
use crate::hub::{Hub, InputsMsg};

const LOCK_FILE: &str = "flake.lock";

struct Fixture {
    loaded: tempfile::TempDir,
    project: tempfile::TempDir,
    runner: Arc<ScriptedRunner>,
    hub: Arc<Hub>,
}

impl Fixture {
    fn new() -> Self {
        Self::answering(|_| Ok(success("")))
    }

    fn answering(
        answer: impl Fn(&Call) -> Result<drakeflake_exec::Captured, drakeflake_exec::ExecError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        let (runner, exec) = ScriptedRunner::start(answer);
        let hub = Arc::new(Hub::with_context(exec));
        let loaded = tempfile::tempdir().unwrap();
        set_target(&hub, Some(local_target(loaded.path())));

        Self {
            loaded,
            project: tempfile::tempdir().unwrap(),
            runner,
            hub,
        }
    }

    fn write(&self, set: &ChangeSet) -> Outcome {
        let told = Mutex::new(Vec::new());

        let outcome = Exclusive::detached(&self.hub).write_changes(set, |progress| {
            told.lock().unwrap().push(progress);
        });

        let told = told.into_inner().unwrap();
        assert!(matches!(told.as_slice(), [Progress::Written(first)] if *first == outcome));
        outcome
    }

    fn set(&self, own: Vec<FileChange>) -> ChangeSet {
        ChangeSet::new(own, Affects::Anything).in_project(Project {
            dir: self.project.path().to_path_buf(),
            locked: Vec::new(),
        })
    }

    fn read(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.project.path().join(file)).ok()
    }

    fn put(&self, file: &str, text: &str) {
        std::fs::write(self.project.path().join(file), text).unwrap();
    }

    fn git_calls(&self) -> Vec<String> {
        self.runner
            .calls()
            .iter()
            .filter(|call| call.program == "git")
            .map(|call| crate::hub::test_support::texts(&call.args).join(" "))
            .collect()
    }
}

fn change(file: &str, before: &str, after: &str) -> FileChange {
    FileChange {
        file: file.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
        diff: String::new(),
    }
}

#[test]
fn new_files_go_to_the_project_and_the_loaded_flake_stays() {
    let fixture = Fixture::new();
    let set = fixture.set(vec![
        change("shell.nix", "", "{ }"),
        change(ENVRC, "", "use flake\n"),
    ]);

    assert_eq!(fixture.write(&set), Outcome::Succeeded);
    assert_eq!(fixture.read("shell.nix").unwrap(), "{ }");
    assert_eq!(fixture.read(ENVRC).unwrap(), "use flake\n");
    assert_eq!(std::fs::read_dir(fixture.loaded.path()).unwrap().count(), 0);

    let told = fixture.hub.mail().inputs.take();
    assert!(
        !told
            .iter()
            .any(|message| matches!(message, InputsMsg::Updated))
    );
}

#[test]
fn a_project_needs_no_loaded_flake() {
    let fixture = Fixture::new();
    set_target(&fixture.hub, None);

    let set = fixture.set(vec![change("a.nix", "", "1")]);
    assert_eq!(fixture.write(&set), Outcome::Succeeded);
}

#[test]
fn undo_removes_what_was_created() {
    let fixture = Fixture::new();
    fixture.put("old.nix", "1");

    let set = fixture.set(vec![
        change("old.nix", "1", "2"),
        change("new.nix", "", "3"),
        change(ENVRC, "", "use flake\n"),
    ]);

    assert_eq!(fixture.write(&set), Outcome::Succeeded);
    assert_eq!(fixture.write(&set.reversed()), Outcome::Succeeded);

    assert_eq!(fixture.read("old.nix").unwrap(), "1");
    assert_eq!(fixture.read("new.nix"), None);
    assert_eq!(fixture.read(ENVRC), None);
}

#[test]
fn undo_of_a_new_flake_takes_its_lock_along() {
    let fixture = Fixture::new();
    fixture.put(FLAKE_FILE, "{ }");
    fixture.put(LOCK_FILE, "{}");

    let set = fixture.set(vec![change(FLAKE_FILE, "", "{ }")]);
    assert_eq!(fixture.write(&set.reversed()), Outcome::Succeeded);

    assert_eq!(fixture.read(FLAKE_FILE), None);
    assert_eq!(fixture.read(LOCK_FILE), None);
}

#[test]
fn undo_leaves_a_file_that_was_edited_since() {
    let fixture = Fixture::new();
    fixture.put("a.nix", "edited");
    fixture.put(ENVRC, "use flake\n");

    let set = fixture.set(vec![
        change(ENVRC, "", "use flake\n"),
        change("a.nix", "", "1"),
    ]);

    assert_eq!(fixture.write(&set.reversed()), Outcome::Failed);
    assert_eq!(fixture.read("a.nix").unwrap(), "edited");
    assert_eq!(fixture.read(ENVRC).unwrap(), "use flake\n");
}

#[test]
fn an_existing_file_is_never_written_over() {
    let fixture = Fixture::new();
    fixture.put(ENVRC, "");
    let target = fixture.loaded.path().join("elsewhere.nix");
    symlink(&target, fixture.project.path().join("link.nix")).unwrap();

    for file in [ENVRC, "link.nix"] {
        let set = fixture.set(vec![
            change("first.nix", "", "1"),
            change(file, "", "use flake\n"),
        ]);

        assert_eq!(fixture.write(&set), Outcome::Failed, "{file}");
        assert_eq!(fixture.read("first.nix"), None, "{file}");
    }

    assert_eq!(fixture.read(ENVRC).unwrap(), "");
    assert!(!target.exists());
    assert!(
        console_lines(&fixture.hub)
            .iter()
            .any(|line| line.contains("exists already"))
    );
}

#[test]
fn a_path_out_of_the_project_is_refused() {
    let fixture = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    symlink(outside.path(), fixture.project.path().join("link")).unwrap();
    let absolute = outside.path().join("a.nix").display().to_string();

    for file in [
        "../a.nix",
        "x/../../a.nix",
        "./a.nix",
        "link/a.nix",
        &absolute,
        "",
    ] {
        assert!(
            matches!(
                new_file(fixture.project.path(), file),
                Err(FileError::Outside(_))
            ),
            "{file}"
        );

        let set = fixture.set(vec![change(file, "", "1")]);
        assert_eq!(fixture.write(&set), Outcome::Failed, "{file}");
    }

    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn only_nix_files_and_the_envrc_are_created() {
    let fixture = Fixture::new();

    for file in ["a.sh", ".bashrc", "sub/.envrc", "nix"] {
        assert!(
            matches!(
                new_file(fixture.project.path(), file),
                Err(FileError::NotAFile(_))
            ),
            "{file}"
        );
    }
}

#[test]
fn git_learns_of_new_nix_files_alone_and_forgets_them_again() {
    let fixture = Fixture::new();
    std::fs::create_dir_all(fixture.project.path().join(".git")).unwrap();

    let set = fixture.set(vec![
        change("a.nix", "", "1"),
        change(ENVRC, "", "use flake\n"),
    ]);

    fixture.write(&set);
    let [added] = fixture.git_calls().try_into().unwrap();
    assert!(added.ends_with("add --intent-to-add -- a.nix"), "{added}");

    fixture.write(&set.reversed());
    assert!(
        fixture
            .git_calls()
            .iter()
            .any(|call| call.ends_with("rm --cached --ignore-unmatch -q -- a.nix"))
    );
}

#[test]
fn a_file_that_git_ignores_does_not_stay() {
    let fixture = Fixture::answering(|_| Ok(failure("The following paths are ignored")));
    std::fs::create_dir_all(fixture.project.path().join(".git")).unwrap();

    let set = fixture.set(vec![change("a.nix", "", "1")]);
    assert_eq!(fixture.write(&set), Outcome::Failed);
    assert_eq!(fixture.read("a.nix"), None);
}

#[test]
fn only_a_new_project_is_locked() {
    let fixture = Fixture::new();
    let locks = |before: &str, after: &str| {
        fixture
            .set(vec![change(FLAKE_FILE, before, after)])
            .changes_inputs()
    };

    assert!(locks("", "{ }"));
    assert!(!locks("{ }", "{ a = 1; }"));
    assert!(!locks("{ }", ""));

    let loaded = ChangeSet::new(vec![change(FLAKE_FILE, "{ }", "1")], Affects::Anything);
    assert!(loaded.changes_inputs());
}
