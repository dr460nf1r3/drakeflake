use std::path::PathBuf;

use drakeflake_checkup::{CheckupError, Kind, Reason, Remark, Useless};
use drakeflake_exec::ExecError;
use drakeflake_validate::Site;

use super::*;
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
    model.handle(checked_message(findings));
    model
}

fn checked_message(findings: Vec<Finding>) -> CheckupMsg {
    CheckupMsg::Checked(Ok(Checkup {
        target: drakeflake_flake::Target::default(),
        dir: PathBuf::from("/flake"),
        findings,
        missing: vec![Tool::Statix],
        problems: vec!["deadnix: no".to_owned()],
    }))
}

fn planned(number: PlanNumber, file: &str, diff: &str) -> CheckupMsg {
    CheckupMsg::Planned {
        number,
        result: Ok(FixPlan {
            changes: vec![FileChange {
                file: file.to_owned(),
                before: String::new(),
                after: String::new(),
                diff: diff.to_owned(),
            }],
            touched: Vec::new(),
        }),
        notes: Vec::new(),
    }
}

#[test]
fn a_plan_that_was_closed_cannot_replace_the_next_one() {
    let mut model = checked(vec![finding(Kind::DeadCode, Some(Fix::DeadCode))]);

    model.plan_fixes(vec!["0".to_owned()]);
    let all = model.plan_number;
    model.drop_plan();
    assert!(!model.planning());

    model.plan_fixes(vec!["0".to_owned()]);
    model.handle(planned(model.plan_number, "one.nix", ""));
    model.handle(planned(all, "all.nix", ""));

    assert_eq!(model.plan()[0]["file"], "one.nix");
}

#[test]
fn another_target_drops_the_findings_and_the_plan() {
    let mut model = checked(vec![finding(Kind::DeadCode, Some(Fix::DeadCode))]);
    model.plan_fixes(vec!["0".to_owned()]);
    let old = model.plan_number;

    model.handle(CheckupMsg::Reset);
    model.handle(planned(old, "all.nix", ""));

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

    model.handle(CheckupMsg::Checked(Err(CheckupFailure::NotLocal)));

    assert_eq!(model.rows()[0]["kind"], "lint");
    assert!(model.error().contains("local folder"));
}

#[test]
fn a_cancelled_check_is_no_error() {
    let mut model = CheckupModel::default();

    model.handle(CheckupMsg::Checked(Err(CheckupError::Run(
        ExecError::Cancelled(None),
    )
    .into())));

    assert_eq!(model.error(), "");
    assert!(!model.checked());
}

#[test]
fn a_long_diff_is_cut() {
    let mut model = CheckupModel::default();

    model.handle(planned(
        PlanNumber::default(),
        "a.nix",
        &"+line\n".repeat(DIFF_LINES + 5),
    ));

    let plan = model.plan();
    assert_eq!(plan[0]["more"], 5_i32);
    assert_eq!(
        plan[0]["diff"].as_str().unwrap().lines().count(),
        DIFF_LINES
    );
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
    model.handle(CheckupMsg::Useless(Ok(vec![useless(1), useless(1)])));
    model.handle(CheckupMsg::Useless(Ok(vec![useless(5)])));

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

    model.handle(CheckupMsg::Useless(Ok(Vec::new())));
    model.start();
    model.handle(CheckupMsg::Checked(Err(CheckupFailure::NotLocal)));
    assert_eq!(model.useless()["searching"], false);

    let again = checked_message(Vec::new());
    model.handle(again);
    assert_eq!(model.useless()["searching"], true);
}

#[test]
fn the_end_of_a_stopped_search_does_not_end_the_next_one() {
    let mut model = checked(Vec::new());
    let cancelled =
        || CheckupMsg::Useless(Err(CheckupError::Run(ExecError::Cancelled(None)).into()));

    model.search_useless();
    model.handle(cancelled());
    assert_eq!(model.useless()["searching"], true);

    model.search_useless();
    model.handle(cancelled());
    assert_eq!(model.useless()["searching"], false);
    assert_eq!(model.error(), "");
}

#[test]
fn the_notes_go_with_their_plan() {
    let mut model = checked(vec![useless(1)]);

    model.handle(CheckupMsg::Planned {
        number: model.plan_number,
        result: Ok(FixPlan::default()),
        notes: vec!["a stays.".to_owned()],
    });
    assert_eq!(model.useless()["notes"], json!(["a stays."]));

    model.drop_plan();
    assert_eq!(model.useless()["notes"], json!([]));
}
