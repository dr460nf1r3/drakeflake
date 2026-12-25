mod adoptions;
mod entries;
mod moves;
mod owners;
mod placements;
mod values;

use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::sync::Mutex;

use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_file::ManagedStateExt as _;
use drakeflake_plan::HEADER;
use drakeflake_state::ManagedState;

use super::*;
use crate::hub::changeset::{FileError, inside};
use crate::hub::operations::Exclusive;
use crate::hub::test_support::{
    bool_state, console_lines, has_own_state, local_target, set_target,
};

const OWN: &str = "{ ... }:\n{\n  services.a.enable = false;\n}\n";

const GRAPH: &str = r#"{"alpha":["/nix/store/x-source/own.nix"],"beta":["/nix/store/x-source/other.nix"],"box":["/nix/store/x-source/flake.nix","/nix/store/x-source/own.nix","/nix/store/x-source/hosts/alpha.nix","/nix/store/x-source/drakeflake.nix"]}"#;

struct Fixture {
    dir: tempfile::TempDir,
    hub: Arc<Hub>,
    value: Arc<Mutex<&'static str>>,
    definitions: Arc<Mutex<&'static str>>,
    /// What each host imports.
    graph: Arc<Mutex<&'static str>>,
}

impl Fixture {
    /// The host `box` imports `own.nix`. Every option has the value of `answer`.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("own.nix"), OWN).unwrap();
        std::fs::write(dir.path().join("flake.nix"), "{ }\n").unwrap();
        let value = Arc::new(Mutex::new("true"));
        let shared = Arc::clone(&value);
        let definitions = Arc::new(Mutex::new("null"));
        let defined = Arc::clone(&definitions);
        let graph = Arc::new(Mutex::new(GRAPH));
        let listed = Arc::clone(&graph);

        let (_runner, exec) = ScriptedRunner::start(move |call| {
            let apply = call.arg_after("--apply").unwrap_or_default();

            Ok(if apply.contains("onlyDefault") {
                success(*defined.lock().unwrap())
            } else if apply.contains("system ? graph") {
                success(*listed.lock().unwrap())
            } else {
                reply(call, *shared.lock().unwrap())
            })
        });

        let hub = Arc::new(Hub::with_context(exec));
        set_target(&hub, Some(local_target(dir.path())));
        hub.session().set_auto_commit(false);
        hub.set_layout(LayoutConfig {
            mode: LayoutMode::Single,
            ..LayoutConfig::default()
        });

        Self {
            dir,
            hub,
            value,
            definitions,
            graph,
        }
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(file)).unwrap()
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.dir.path().join(file), text).unwrap();
    }

    fn manage(&self, state: &ManagedState) {
        self.write("drakeflake.nix", &state.render().unwrap());
        self.hub.session().set_staged_plan(state.clone());
    }

    fn change(&self, input: &str) -> Result<OwnPlan, OwnFileError> {
        plan::change(
            &self.hub,
            &self.hub.nix(),
            &enable(),
            Path::new("own.nix"),
            input,
        )
    }

    fn apply(&self, set: &ChangeSet) -> (Outcome, Vec<Verdict>) {
        let verdicts = Mutex::new(Vec::new());

        let outcome = Exclusive::detached(&self.hub).write_changes(set, |progress| {
            if let Progress::Verified(verdict) = progress {
                verdicts.lock().unwrap().push(verdict);
            }
        });

        (outcome, verdicts.into_inner().unwrap())
    }
}

fn enable() -> OwnOption {
    OwnOption {
        name: "services.a.enable".into(),
        type_name: "boolean".to_owned(),
    }
}

fn git(
    args: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
    cwd: Option<&Path>,
) -> Captured {
    let mut command = std::process::Command::new("git");
    command.args(args);

    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }

    let output = command.output().unwrap();
    Captured::new(
        output.status.code(),
        output.stdout,
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn reply(call: &Call, value: &str) -> Captured {
    let apply = call.arg_after("--apply").unwrap_or_default();

    match call.program.to_str().unwrap() {
        "nix-instantiate" => success(""),
        "git" => git(call.args.iter(), call.cwd.as_deref()),
        "nix" if apply.contains("hmTree") && apply.contains("elemOf") => {
            success(r#"{"type":"boolean","result":"ok"}"#)
        }
        "nix" if value.starts_with("error") => failure(value),
        "nix" => success(value),
        _ => failure("no"),
    }
}

#[test]
fn only_plain_files_inside_the_flake_folder_are_touched() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("far.nix"), OWN).unwrap();

    let fixture = Fixture::new();
    let dir = fixture.dir.path();
    symlink(outside.path().join("far.nix"), dir.join("link.nix")).unwrap();
    symlink(outside.path(), dir.join("folder")).unwrap();
    symlink(dir.join("own.nix"), dir.join("near.nix")).unwrap();
    fixture.write("drakeflake.nix", &format!("{HEADER}{OWN}"));
    fixture.write("locked.nix", OWN);
    fixture.write("notes.txt", OWN);
    std::fs::set_permissions(
        dir.join("locked.nix"),
        std::fs::Permissions::from_mode(0o444),
    )
    .unwrap();

    let refusal = |file: &str| {
        place(
            &Files::look(dir.to_path_buf()),
            &enable(),
            PathBuf::from(file),
        )
        .input
        .unwrap_err()
    };

    for file in ["link.nix", "folder/far.nix", "/nix/store"] {
        assert!(
            matches!(refusal(file), OwnFileError::File(FileError::Outside(_))),
            "{file}"
        );
    }

    assert!(matches!(
        refusal("notes.txt"),
        OwnFileError::File(FileError::NotAFile(_))
    ));
    assert!(matches!(
        refusal("locked.nix"),
        OwnFileError::File(FileError::ReadOnly(_))
    ));
    assert!(matches!(
        refusal("drakeflake.nix"),
        OwnFileError::File(FileError::Generated(_))
    ));
    assert_eq!(inside(dir, Path::new("near.nix")).unwrap().name, "own.nix");
    assert_eq!(
        place(
            &Files::look(dir.to_path_buf()),
            &enable(),
            dir.join("own.nix")
        )
        .input
        .unwrap(),
        "false"
    );
}

#[test]
fn a_change_names_the_hosts_and_is_checked_after_the_write() {
    let fixture = Fixture::new();
    let plan = fixture.change("true").unwrap();

    assert_eq!(
        plan.hosts,
        [Hosts {
            names: vec!["alpha".to_owned(), "box".to_owned()],
            incomplete: false,
        }]
    );
    assert_eq!(fixture.read("own.nix"), OWN);

    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert_eq!(fixture.read("own.nix"), OWN.replace("false", "true"));

    let (undone, unchecked) = fixture.apply(&plan.changes.reversed());
    assert!(undone.is_success());
    assert_eq!(unchecked, []);
    assert_eq!(fixture.read("own.nix"), OWN);
}

#[test]
fn another_value_than_wanted_is_told() {
    let fixture = Fixture::new();
    let plan = fixture.change("true").unwrap();
    *fixture.value.lock().unwrap() = "false";

    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert!(matches!(
        verdicts.as_slice(),
        [Verdict::Different {
            option: _,
            value: _
        }]
    ));
}

#[test]
fn a_file_edited_after_the_review_is_left_alone() {
    let fixture = Fixture::new();
    let plan = fixture.change("true").unwrap();
    let edited = format!("{OWN}# mine\n");
    fixture.write("own.nix", &edited);

    assert_eq!(fixture.apply(&plan.changes).0, Outcome::Failed);
    assert_eq!(fixture.read("own.nix"), edited);
}

#[test]
fn a_file_that_became_a_link_to_the_outside_is_left_alone() {
    let fixture = Fixture::new();
    let plan = fixture.change("true").unwrap();
    let outside = tempfile::tempdir().unwrap();
    let far = outside.path().join("own.nix");
    std::fs::write(&far, OWN).unwrap();
    std::fs::remove_file(fixture.dir.path().join("own.nix")).unwrap();
    symlink(&far, fixture.dir.path().join("own.nix")).unwrap();

    assert_eq!(fixture.apply(&plan.changes).0, Outcome::Failed);
    assert_eq!(std::fs::read_to_string(&far).unwrap(), OWN);
}

#[test]
fn the_same_value_is_no_change() {
    assert!(matches!(
        Fixture::new().change("false"),
        Err(OwnFileError::File(FileError::SameValue))
    ));
}

#[test]
fn renames_share_a_file_and_name_what_stays() {
    let fixture = Fixture::new();
    fixture.write(
        "own.nix",
        "{\n  a.old = 1;\n  b.old = 2;\n  c.old = 3; c.new = 4;\n}\n",
    );

    let renaming = |name: &str| Renaming {
        from: format!("{name}.old").into(),
        to: format!("{name}.new").into(),
        file: "own.nix".into(),
    };

    let plan = plan::rename(
        &fixture.hub,
        &fixture.hub.nix(),
        &["a", "b", "c"].map(renaming),
    )
    .unwrap();

    assert_eq!(plan.changes.own().len(), 1);
    assert_eq!(
        plan.changes.own()[0].after,
        "{\n  a.new = 1;\n  b.new = 2;\n  c.old = 3; c.new = 4;\n}\n"
    );
    assert_eq!(plan.notes.len(), 1);
    assert!(plan.notes[0].contains("already sets c.new"));
    plan::rename(&fixture.hub, &fixture.hub.nix(), &[renaming("c")]).unwrap_err();
}

#[test]
fn a_name_below_a_user_is_renamed_in_a_home_module() {
    let fixture = Fixture::new();
    fixture.write("home.nix", "{ programs.a.old = 1; }\n");

    let renaming = Renaming {
        from: "home-manager.users.alice.programs.a.old".into(),
        to: "home-manager.users.alice.programs.a.new".into(),
        file: "home.nix".into(),
    };

    let plan = plan::rename(&fixture.hub, &fixture.hub.nix(), &[renaming]).unwrap();
    assert_eq!(plan.changes.own()[0].after, "{ programs.a.new = 1; }\n");
    assert!(plan.hosts[0].incomplete);
}
