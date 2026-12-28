mod recorded;

use std::path::PathBuf;

use drakeflake_checkup::{Kind, Reason, Remark, Useless};
use drakeflake_validate::Site;

use super::*;
use crate::hub::Unanswered;
use crate::hub::changeset::{Affects, ChangeSet, FileChange};
use crate::hub::checkup::CheckupFailure;

fn finding(kind: Kind, fix: Option<Fix>) -> Finding {
    Finding {
        kind,
        file: "sub/a.nix".to_owned(),
        site: Site { line: 3, column: 1 },
        text: "text".to_owned(),
        fix,
    }
}

fn checked(findings: Vec<Finding>) -> CheckupModel {
    let mut model = CheckupModel::default();
    check(&mut model, Ok(findings));
    model
}

fn check(model: &mut CheckupModel, result: Result<Vec<Finding>, Unanswered<CheckupFailure>>) {
    let result = result.map(|findings| Checkup {
        dir: PathBuf::from("/flake"),
        findings,
        missing: vec![Tool::Statix],
        problems: vec!["deadnix: no".to_owned()],
    });

    let reply = model.checking.pretend((), result);
    model.handle(CheckupMsg::Checked(reply));
}

fn search(model: &mut CheckupModel, found: Vec<Finding>) {
    let reply = model.useless.pretend(found);
    model.handle(CheckupMsg::Useless(reply));
}

fn plan() -> FixPlan {
    FixPlan {
        changes: ChangeSet::new(
            vec![FileChange {
                file: "all.nix".to_owned(),
                before: String::new(),
                after: String::new(),
                diff: String::new(),
            }],
            Affects::Anything,
        ),
        notes: vec!["a stays.".to_owned()],
    }
}

#[test]
fn a_plan_that_was_closed_does_not_come_back() {
    let mut model = checked(vec![finding(Kind::DeadCode, Some(Fix::DeadCode))]);
    let late = model.planning.pretend((), Ok(plan()));

    model.drop_plan();
    assert!(!model.planning());

    model.plan_fixes(vec!["0".to_owned()]);
    model.handle(CheckupMsg::Planned(late));
    assert!(model.planning());
    assert_eq!(model.plan(), json!([]));
}

#[test]
fn another_target_drops_the_findings_and_the_plan() {
    let mut model = checked(vec![finding(Kind::DeadCode, Some(Fix::DeadCode))]);
    let late = model.planning.pretend((), Ok(plan()));

    model.handle(CheckupMsg::Reset);
    model.handle(CheckupMsg::Planned(late));

    assert!(!model.checked());
    assert!(!model.planning());
    assert_eq!(model.plan(), json!([]));
}

#[test]
fn a_row_says_where_and_whether_it_can_be_fixed() {
    let model = checked(vec![
        finding(Kind::DeadCode, Some(Fix::DeadCode)),
        finding(Kind::SecondCopy, None),
    ]);

    let rows = model.rows();
    assert_eq!(rows[0]["kind"], "dead");
    assert_eq!(rows[0]["path"], "/flake/sub/a.nix");
    assert_eq!(rows[0]["fixable"], true);
    assert_eq!(rows[1]["id"], "1");
    assert_eq!(rows[1]["fixable"], false);
    assert_eq!(model.missing(), json!(["statix"]));
    assert_eq!(model.problems(), json!(["deadnix: no"]));
}

#[test]
fn a_failed_check_keeps_the_last_findings() {
    let mut model = checked(vec![finding(Kind::Lint, None)]);

    check(
        &mut model,
        Err(Unanswered::Failed(CheckupFailure::NotLocal)),
    );

    assert_eq!(model.rows()[0]["kind"], "lint");
    assert!(model.error().contains("local folder"));
}

#[test]
fn a_check_that_a_reload_stopped_starts_again() {
    for stopped in [Unanswered::Stopped, Unanswered::NoTarget] {
        let mut model = checked(vec![finding(Kind::Lint, None)]);
        check(&mut model, Err(stopped));

        assert_eq!(model.error(), "");
        assert!(model.checking());
        assert!(!model.checking.is_running());

        model.handle(CheckupMsg::Reloaded);
        assert!(model.checking.is_running());
    }
}

#[test]
fn a_reload_alone_checks_nothing() {
    let mut model = checked(vec![finding(Kind::Lint, None)]);
    model.handle(CheckupMsg::Reloaded);
    assert!(!model.checking());
}

#[test]
fn a_new_system_may_have_the_missing_tool() {
    let mut model = checked(vec![]);
    model.handle(CheckupMsg::Activated);
    assert!(model.checking());

    let mut unused = CheckupModel::default();
    unused.handle(CheckupMsg::Activated);
    assert!(!unused.checking());
}

#[test]
fn nothing_to_plan_does_not_wait() {
    let mut model = checked(vec![finding(Kind::Lint, None)]);
    model.plan_fixes(["0", "7", "x"].map(str::to_owned).to_vec());
    assert!(!model.planning());
}

#[test]
fn before_the_first_check_every_list_is_empty() {
    let model = CheckupModel::default();
    assert_eq!(model.rows(), json!([]));
    assert_eq!(model.missing(), json!([]));
    assert_eq!(model.problems(), json!([]));
    assert_eq!(model.plan(), json!([]));
}

fn useless(files: usize) -> Finding {
    let files = (0..files).map(|number| format!("{number}.nix")).collect();

    finding(
        Kind::Useless(Useless {
            reason: Reason::SetTwice(files),
            remark: Some(Remark::Goes),
            refusal: None,
        }),
        Some(Fix::RemoveSetting {
            option: "a".into(),
            imported_by: drakeflake_edit::ImportedBy::System,
        }),
    )
}

#[test]
fn a_new_search_replaces_the_settings_and_keeps_the_rest() {
    let mut model = checked(vec![finding(Kind::Lint, None)]);
    search(&mut model, vec![useless(1), useless(1)]);
    search(&mut model, vec![useless(5)]);

    let rows = model.rows();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(rows[0]["kind"], "lint");
    assert_eq!(
        rows[1]["other"],
        json!({ "reason": "twice", "files": "0.nix, 1.nix, 2.nix, …", "comment": "goes", "refusal": "" })
    );
    assert_eq!(model.useless()["searched"], true);
}

#[test]
fn a_check_repeats_the_search_that_was_made() {
    let mut model = checked(Vec::new());
    assert_eq!(model.useless()["searching"], false);

    search(&mut model, Vec::new());
    check(
        &mut model,
        Err(Unanswered::Failed(CheckupFailure::NotLocal)),
    );
    assert_eq!(model.useless()["searching"], false);

    check(&mut model, Ok(Vec::new()));
    assert_eq!(model.useless()["searching"], true);
}

#[test]
fn the_notes_go_with_their_plan() {
    let mut model = checked(vec![useless(1)]);

    let reply = model.planning.pretend((), Ok(plan()));
    model.handle(CheckupMsg::Planned(reply));
    assert_eq!(model.useless()["notes"], json!(["a stays."]));

    model.drop_plan();
    assert_eq!(model.useless()["notes"], json!([]));
}
