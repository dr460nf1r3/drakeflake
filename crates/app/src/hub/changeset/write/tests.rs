use std::sync::{Arc, Mutex};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::{console_lines, local_target, set_target};

const LOCK: &str = "{ \"nodes\": { \"root\": { } }, \"root\": \"root\", \"version\": 7 }\n";

struct Fixture {
    dir: tempfile::TempDir,
    hub: Arc<Hub>,
}

impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();

        for (file, text) in files {
            std::fs::write(dir.path().join(file), text).unwrap();
        }

        let (_runner, exec) = ScriptedRunner::start(|_| Ok(success("")));
        let hub = Arc::new(Hub::with_context(exec));
        set_target(&hub, Some(local_target(dir.path())));
        Self { dir, hub }
    }

    fn read(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.dir.path().join(file)).ok()
    }

    fn write(&self, own: Vec<FileChange>) -> (Outcome, usize) {
        let told = Mutex::new(Vec::new());
        let set = ChangeSet::new(own, Affects::Anything);

        let outcome = Exclusive::detached(&self.hub).write_changes(&set, |progress| {
            told.lock().unwrap().push(progress);
        });

        let told = told.into_inner().unwrap();
        assert!(matches!(told.as_slice(), [Progress::Written(first)] if *first == outcome));

        let updated = self
            .hub
            .mail()
            .inputs
            .take()
            .into_iter()
            .filter(|message| matches!(message, InputsMsg::Updated))
            .count();

        (outcome, updated)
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
fn a_file_edited_since_puts_the_others_back() {
    let fixture = Fixture::new(&[("a.nix", "1"), ("b.nix", "edited")]);

    let (outcome, _) = fixture.write(vec![change("a.nix", "1", "2"), change("b.nix", "1", "2")]);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(fixture.read("a.nix").unwrap(), "1");
    assert_eq!(fixture.read("b.nix").unwrap(), "edited");
    assert!(
        console_lines(&fixture.hub)
            .iter()
            .any(|line| line.contains("b.nix was not changed"))
    );
}

#[test]
fn files_other_than_the_flake_need_no_new_lock() {
    let fixture = Fixture::new(&[("a.nix", "1")]);

    assert_eq!(
        fixture.write(vec![change("a.nix", "1", "2")]),
        (Outcome::Succeeded, 0)
    );
    assert_eq!(fixture.read("a.nix").unwrap(), "2");

    let lines = console_lines(&fixture.hub);
    assert!(lines.contains(&"Changed a.nix".to_owned()));
    assert!(!lines.iter().any(|line| line.contains("flake lock")));
}

#[test]
fn a_flake_nix_refuses_is_put_back_with_its_lock() {
    let fixture = Fixture::new(&[(FLAKE_FILE, "{ }"), (LOCK_FILE, LOCK)]);

    assert_eq!(
        fixture.write(vec![change(FLAKE_FILE, "{ }", "no flake {")]),
        (Outcome::Failed, 0)
    );
    assert_eq!(fixture.read(FLAKE_FILE).unwrap(), "{ }");
    assert_eq!(fixture.read(LOCK_FILE).unwrap(), LOCK);
}

#[test]
fn a_later_step_that_fails_puts_the_lock_back() {
    for before in [Some(LOCK), None] {
        let fixture = Fixture::new(&[("a.nix", "2"), (LOCK_FILE, "new")]);
        let own = change("a.nix", "1", "2");

        Exclusive::detached(&fixture.hub).put_back(&PutBack {
            dir: fixture.dir.path().to_path_buf(),
            files: vec![&own],
            lock: before.map_or(LockBefore::Missing, |text| {
                LockBefore::Text(text.to_owned())
            }),
        });

        assert_eq!(fixture.read("a.nix").unwrap(), "1");
        assert_eq!(fixture.read(LOCK_FILE).as_deref(), before);
    }
}

#[test]
fn changed_inputs_are_read_again() {
    const FLAKE: &str = "{ outputs = _: { }; }\n";

    let fixture = Fixture::new(&[(FLAKE_FILE, FLAKE)]);

    let can_lock = std::process::Command::new("nix")
        .args(drakeflake_flake::NIX_FEATURES)
        .args(["flake", "lock"])
        .current_dir(fixture.dir.path())
        .output()
        .is_ok_and(|done| done.status.success());

    if !can_lock {
        return;
    }

    let after = "{ outputs = _: { a = 1; }; }\n";
    assert_eq!(
        fixture.write(vec![change(FLAKE_FILE, FLAKE, after)]),
        (Outcome::Succeeded, 1)
    );
}

#[test]
fn a_change_without_named_options_reads_every_value_again() {
    let before = || {
        Some(BeforeWrite {
            fingerprint: String::new(),
            state: ManagedState::default(),
        })
    };

    let named = ChangeSet::new(Vec::new(), Affects::Options(vec!["a.b".into()]));
    let (previous, options) = to_read_again(&named, before());
    assert!(previous.is_some());
    assert_eq!(options, [OptionName::from("a.b")]);

    let (nothing, every) = to_read_again(&ChangeSet::default(), before());
    assert!(nothing.is_none());
    assert_eq!(every, Vec::<OptionName>::new());
}
