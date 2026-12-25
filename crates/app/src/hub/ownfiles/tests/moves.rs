use drakeflake_state::{InputMode, ManagedOption};

use super::*;
use crate::hub::changeset::{Affects, Handover};
use crate::hub::ownfiles::moving::leading;
use crate::hub::{Mode, commit};

#[test]
fn a_move_writes_both_files_or_none() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_move_writes_both_files_or_none"
    )) {
        return;
    }

    let fixture = Fixture::new();
    let state = bool_state(&[("services.b.enable", "true"), ("services.c.enable", "true")]);
    fixture.manage(&state);
    let name = OptionName::from("services.b.enable");
    let nix = fixture.hub.nix();

    assert_eq!(
        moving::targets(&fixture.hub, &nix, &name).unwrap(),
        [MoveTarget {
            file: "own.nix".to_owned(),
            refusal: String::new(),
        }]
    );

    let plan = moving::plan(&fixture.hub, &nix, &name, "own.nix").unwrap();
    let before = fixture.read("drakeflake.nix");
    assert_eq!(plan.changes.generated().len(), 1);

    fixture.write("own.nix", &format!("{OWN}\n"));
    assert_eq!(fixture.apply(&plan.changes).0, Outcome::Failed);
    assert_eq!(fixture.read("drakeflake.nix"), before);

    fixture.write("own.nix", OWN);
    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success(), "{:?}", console_lines(&fixture.hub));
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert_eq!(
        fixture.read("own.nix"),
        "{ ... }:\n{\n  services.a.enable = false;\n  services.b.enable = true;\n}\n"
    );
    assert!(!fixture.read("drakeflake.nix").contains("services.b"));

    assert!(fixture.apply(&plan.changes.reversed()).0.is_success());
    assert_eq!(fixture.read("own.nix"), OWN);
    assert_eq!(fixture.read("drakeflake.nix"), before);
}

#[test]
fn a_generated_file_edited_after_the_review_stops_the_move() {
    let fixture = Fixture::new();
    fixture.manage(&bool_state(&[("services.b.enable", "true")]));
    let plan = moving::plan(
        &fixture.hub,
        &fixture.hub.nix(),
        &"services.b.enable".into(),
        "own.nix",
    )
    .unwrap();

    let other = bool_state(&[("services.b.enable", "true"), ("x", "true")]);
    fixture.write("drakeflake.nix", &other.render().unwrap());

    assert_eq!(fixture.apply(&plan.changes).0, Outcome::Failed);
    assert_eq!(fixture.read("own.nix"), OWN);
}

#[test]
fn a_moved_path_leads_to_the_same_file() {
    let fixture = Fixture::new();
    let state = ManagedState {
        options: [(
            "sops.defaultSopsFile".into(),
            ManagedOption {
                mode: InputMode::Expression,
                ..ManagedOption::typed("absolute path", "./secrets.yaml")
            },
        )]
        .into(),
        ..ManagedState::default()
    };

    fixture.manage(&state);
    std::fs::create_dir_all(fixture.dir.path().join("hosts")).unwrap();
    fixture.write("hosts/alpha.nix", OWN);

    let moved = |file: &str| {
        let name = "sops.defaultSopsFile".into();
        let plan = moving::plan(&fixture.hub, &fixture.hub.nix(), &name, file).unwrap();
        plan.changes.own()[0].after.clone()
    };

    let deeper = moved("hosts/alpha.nix");
    assert!(
        deeper.contains("sops.defaultSopsFile = (../secrets.yaml);"),
        "{deeper}"
    );

    let beside = moved("own.nix");
    assert!(
        beside.contains("sops.defaultSopsFile = (./secrets.yaml);"),
        "{beside}"
    );
}

#[test]
fn a_folder_is_reached_from_another_one() {
    let folder = |from: &str, to: &str| leading(Path::new(from), Path::new(to));

    assert_eq!(folder("", "").as_deref(), Some(""));
    assert_eq!(folder("a/b", "").as_deref(), Some("../../"));
    assert_eq!(folder("a/b", "a/c").as_deref(), Some("../c/"));
    assert_eq!(folder("", "nixos/x").as_deref(), Some("./nixos/x/"));
    assert_eq!(folder("", "my settings"), None);
    assert_eq!(folder("my settings", "").as_deref(), Some("../"));
}

#[test]
fn settings_that_cannot_move_have_a_reason() {
    let fixture = Fixture::new();
    let mut state = bool_state(&[("services.a.enable", "true"), ("services.b.enable", "true")]);
    fixture.manage(&state);
    let targets =
        |name: &str| moving::targets(&fixture.hub, &fixture.hub.nix(), &name.into()).unwrap_err();

    assert!(matches!(
        targets("services.a.enable"),
        OwnFileError::SetElsewhere(file) if file == "own.nix"
    ));
    assert!(matches!(
        targets("services.x.enable"),
        OwnFileError::NotManaged
    ));

    fixture
        .hub
        .session()
        .set_staged_plan(ManagedState::default());
    assert!(matches!(
        targets("services.b.enable"),
        OwnFileError::Unsaved
    ));

    state.specialisations.insert(
        "game".parse().unwrap(),
        bool_state(&[("services.b.enable", "false")]),
    );
    fixture.manage(&state);
    assert!(matches!(
        targets("services.b.enable"),
        OwnFileError::InSpecialisation
    ));
}

#[test]
fn a_move_commits_both_files_only_when_the_value_stays() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_move_commits_both_files_only_when_the_value_stays"
    )) {
        return;
    }

    for (value, files) in [("true", "drakeflake.nix\nown.nix\n"), ("false", "")] {
        let (fixture, _) = moved_in_git(value);
        assert_eq!(committed(&fixture), files);
    }
}

fn in_git() -> Fixture {
    let fixture = Fixture::new();
    fixture.manage(&bool_state(&[("services.b.enable", "true")]));

    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "t@example.com"],
        &["config", "user.name", "T"],
        &["config", "commit.gpgsign", "false"],
        &["add", "-A"],
        &["commit", "-qm", "start"],
    ] {
        git(args, Some(fixture.dir.path()));
    }

    fixture.hub.session().set_auto_commit(true);
    fixture
}

fn plan_move(fixture: &Fixture) -> OwnPlan {
    let name = "services.b.enable".into();
    moving::plan(&fixture.hub, &fixture.hub.nix(), &name, "own.nix").unwrap()
}

/// Moves `services.b.enable` in a repository. Its value is `value` afterwards.
fn moved_in_git(value: &'static str) -> (Fixture, OwnPlan) {
    let fixture = in_git();
    let plan = plan_move(&fixture);
    *fixture.value.lock().unwrap() = value;
    assert!(fixture.apply(&plan.changes).0.is_success());
    (fixture, plan)
}

fn log(fixture: &Fixture) -> String {
    let subjects = ["log", "--format=%s"];
    git(subjects, Some(fixture.dir.path())).stdout().to_owned()
}

fn committed(fixture: &Fixture) -> String {
    let names = ["diff", "--name-only", "HEAD~1", "HEAD"];
    git(names, Some(fixture.dir.path())).stdout().to_owned()
}

/// Saves a package, as **Apply** does without its rebuild.
fn save(fixture: &Fixture) {
    let run = Exclusive::detached(&fixture.hub);
    let target = fixture.hub.target().unwrap();
    let mut state = ManagedState::default();
    state.packages.insert("git".into());

    let (path, rendered) = run.prepare_plan(&target, &state, Mode::Save).unwrap();
    let prepared = commit::prepare(&run, &target);
    let written = run.save_plan(&path, rendered).unwrap();
    commit::commit_applied(&run, &prepared, &written, None, &state);
}

#[test]
fn the_next_commit_takes_the_files_of_a_move_that_was_kept() {
    if !has_own_state(concat!(
        module_path!(),
        "::the_next_commit_takes_the_files_of_a_move_that_was_kept"
    )) {
        return;
    }

    let warned = |fixture: &Fixture| {
        console_lines(&fixture.hub)
            .iter()
            .any(|line| line.contains("own.nix has other changes"))
    };

    let (kept, _) = moved_in_git("false");
    save(&kept);
    assert_eq!(committed(&kept), "drakeflake.nix\nown.nix\n");
    let message = git(["log", "-1", "--format=%b"], Some(kept.dir.path()));
    assert!(message.stdout().contains("- own.nix updated"));
    assert!(!warned(&kept));

    let (edited, _) = moved_in_git("false");
    edited.write("own.nix", &format!("{}# mine\n", edited.read("own.nix")));
    save(&edited);
    assert_eq!(committed(&edited), "drakeflake.nix\n");
    assert!(warned(&edited));

    let (undone, plan) = moved_in_git("false");
    assert!(undone.apply(&plan.changes.reversed()).0.is_success());
    save(&undone);
    assert_eq!(committed(&undone), "drakeflake.nix\n");
    assert!(!warned(&undone));

    let (by_hand, _) = moved_in_git("false");
    git(["commit", "-qam", "mine"], Some(by_hand.dir.path()));
    save(&by_hand);
    assert_eq!(committed(&by_hand), "drakeflake.nix\n");
    assert!(!warned(&by_hand));
}

#[test]
fn a_file_with_other_work_of_the_user_keeps_the_move_out_of_git() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_file_with_other_work_of_the_user_keeps_the_move_out_of_git"
    )) {
        return;
    }

    let fixture = in_git();
    fixture.write("own.nix", &format!("{OWN}# mine\n"));
    let plan = plan_move(&fixture);

    assert!(fixture.apply(&plan.changes).0.is_success());
    assert!(fixture.read("own.nix").contains("services.b.enable"));
    assert_eq!(log(&fixture), "start\n");
}

#[test]
fn an_undo_leaves_a_file_alone_that_was_edited_since() {
    if !has_own_state(concat!(
        module_path!(),
        "::an_undo_leaves_a_file_alone_that_was_edited_since"
    )) {
        return;
    }

    let (fixture, plan) = moved_in_git("false");
    let edited = format!("{}# mine\n", fixture.read("own.nix"));
    let generated = fixture.read("drakeflake.nix");
    fixture.write("own.nix", &edited);

    assert_eq!(fixture.apply(&plan.changes.reversed()).0, Outcome::Failed);
    assert_eq!(fixture.read("own.nix"), edited);
    assert_eq!(fixture.read("drakeflake.nix"), generated);
}

#[test]
fn generated_files_that_change_with_the_inputs_are_not_committed() {
    if !has_own_state(concat!(
        module_path!(),
        "::generated_files_that_change_with_the_inputs_are_not_committed"
    )) {
        return;
    }

    let fixture = in_git();
    let session = fixture.hub.session();
    let before = bool_state(&[("services.b.enable", "true")]);

    let handover = Handover::plan(
        session,
        &fixture.hub.nix(),
        fixture.dir.path(),
        (before, ManagedState::default()),
    )
    .unwrap();

    let set = ChangeSet::new(Vec::new(), Affects::Anything).with_generated(handover);
    assert!(fixture.apply(&set).0.is_success());
    assert!(!fixture.read("drakeflake.nix").contains("services.b"));
    assert_eq!(log(&fixture), "start\n");
}
