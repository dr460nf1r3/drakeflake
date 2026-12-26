mod real;
mod recorded;

use core::fmt::Write as _;

use drakeflake_closure::ClosureError;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::Unanswered;

const SYSTEM: &str = "/s/a-nixos-system-alpha";
const APP: &str = "/s/c-app-1.0";
const LIB: &str = "/s/f-lib-2.0";

/// `app` needs `lib` over `left` and over `right`. The tools need `lib` as well.
fn closure(tools: usize) -> Arc<Closure> {
    let mut names = String::new();
    let mut infos = String::new();

    for tool in 0..tools {
        write!(names, r#", "/s/t{tool}-tool{tool:03}-1.0""#).unwrap();
        write!(
            infos,
            r#", "/s/t{tool}-tool{tool:03}-1.0": {{"narSize": 1, "references": ["{LIB}"]}}"#
        )
        .unwrap();
    }

    let answer = format!(
        r#"{{
  "{SYSTEM}": {{"narSize": 1, "references": ["/s/b-system-path"{names}]}},
  "/s/b-system-path": {{"narSize": 2, "references": ["{APP}"]}},
  "{APP}": {{"narSize": 4, "references": ["/s/d-left-1.0", "/s/e-right-1.0"]}},
  "/s/d-left-1.0": {{"narSize": 8, "references": ["{LIB}"]}},
  "/s/e-right-1.0": {{"narSize": 16, "references": ["{LIB}"]}},
  "{LIB}": {{"narSize": 32, "references": []}}{infos}
}}"#
    );

    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(&answer))]);
    Arc::new(drakeflake_closure::read(&exec, &[SYSTEM.into()], None).unwrap())
}

fn model(tools: usize) -> DependenciesModel {
    DependenciesModel {
        running: Some(closure(tools)),
        ..DependenciesModel::default()
    }
}

/// The names of the rows, indented as in the tree.
fn tree(model: &DependenciesModel) -> Vec<String> {
    model
        .rows
        .iter()
        .map(|row| {
            let depth = usize::try_from(row.depth).unwrap();
            let again = if row.again { "*" } else { "" };
            format!("{}{}{again}", " ".repeat(depth), row.name)
        })
        .collect()
}

#[test]
fn a_row_opens_down_to_the_next_fork() {
    let mut model = model(0);
    model.begin(LIB.to_owned());
    assert_eq!(tree(&model), ["lib", " right", " left"]);

    model.toggle(1);
    assert_eq!(
        tree(&model),
        [
            "lib",
            " right",
            "  app",
            "   system-path",
            "    nixos-system-alpha",
            " left"
        ]
    );
    assert_eq!(
        model.uses("/s/b-system-path".to_owned())["option"],
        "environment.systemPackages"
    );
    assert_eq!(model.uses(APP.to_owned())["listed"], true);

    model.toggle(5);
    assert_eq!(tree(&model)[6], "  app*");

    model.toggle(1);
    assert!(!model.rows[1].open);
    assert_eq!(tree(&model)[2..4], [" left", "  app"]);
}

#[test]
fn the_ways_down_differ_in_what_two_parts_share() {
    let mut model = model(0);
    model.begin(APP.to_owned());

    model.show_way("needs".to_owned());
    assert_eq!(tree(&model), ["app", " right", " left"]);
    model.toggle(1);
    assert_eq!(tree(&model), ["app", " right", "  lib", " left"]);

    model.show_way("kept".to_owned());
    assert_eq!(tree(&model), ["app", " lib", " right", " left"]);
    assert_eq!(model.rows[2].next, 0_i32);
}

#[test]
fn many_children_come_page_by_page() {
    let mut model = model(120);
    model.begin(LIB.to_owned());

    assert_eq!(model.rows.len(), 1 + 50 + 1);
    let last = |tree: &DependenciesModel| tree.rows.last().unwrap().clone();
    assert_eq!(last(&model).next, 72_i32);

    let before = tree(&model);
    model.toggle(51);
    assert_eq!(tree(&model)[..51], before[..51]);
    model.toggle(101);
    assert_eq!(model.rows.len(), 1 + 122);
    assert_ne!(last(&model).path, "");
}

#[test]
fn a_match_opens_the_ways_to_it_and_nothing_else() {
    let mut model = model(120);
    model.begin(LIB.to_owned());

    let found = model.search("APP".to_owned());
    assert_eq!(found["matches"], 1_i32);
    assert_eq!(found["rows"][0]["path"], APP);

    let row = model.lead_to(APP.to_owned());
    assert_eq!(row, 2_i32);
    assert_eq!(model.target(), "app 1.0");
    assert_eq!(tree(&model), ["lib", " right", "  app", " left"]);

    model.show_all();
    assert_eq!(model.target(), "");
    assert!(model.first_of(APP.to_owned()) > 0_i32);
    assert_eq!(model.lead_to("/s/z-gone".to_owned()), -1_i32);
}

#[test]
fn a_far_child_on_the_way_stays_listed_with_the_others() {
    let mut model = model(120);
    model.begin(SYSTEM.to_owned());
    model.show_way("needs".to_owned());

    let tool = "/s/t99-tool099-1.0";
    assert_eq!(model.first_of(tool.to_owned()), -1_i32);

    model.lead_to(tool.to_owned());
    model.show_all();
    assert!(model.first_of(tool.to_owned()) > 0_i32);
}

#[test]
fn the_root_has_nothing_above_it() {
    let mut model = model(0);
    model.begin(SYSTEM.to_owned());

    assert_eq!(tree(&model), ["nixos-system-alpha"]);
    assert!(!model.rows[0].open);
    assert_eq!(model.search(String::new())["matches"], 0_i32);
}

#[test]
fn the_staged_system_is_only_known_after_a_check() {
    let mut model = model(0);
    model.begin_named("lib".to_owned(), "2.0".to_owned(), true);
    assert_eq!(model.status(), "unchecked");
    assert_eq!(model.row_count(), 0_i32);

    model.handle(DependenciesMsg::Staged(Some(closure(1))));
    model.refresh();
    assert_eq!(model.status(), "ready");
    assert_eq!(model.rows.len(), 4);

    model.handle(DependenciesMsg::Reset);
    model.refresh();
    assert_eq!(model.status(), "unchecked");
    assert_eq!(model.row_count(), 0_i32);
}

#[test]
fn a_page_that_opens_first_waits_for_the_system() {
    let mut model = DependenciesModel::default();
    model.begin_named("lib".to_owned(), String::new(), false);
    assert_eq!(model.status(), "waiting");

    model.handle(DependenciesMsg::Running(closure(0)));
    model.refresh();
    assert_eq!(model.rows.len(), 3);

    model.begin_named("no-such".to_owned(), String::new(), false);
    assert_eq!(model.status(), "missing");
    assert_eq!(model.wanted(), "no-such");
}

#[test]
fn a_new_system_keeps_what_is_open() {
    let mut model = model(0);
    model.begin(LIB.to_owned());
    model.toggle(1);
    let before = tree(&model);

    model.handle(DependenciesMsg::Running(closure(0)));
    model.refresh();
    assert_eq!(tree(&model), before);
}

#[test]
fn another_package_becomes_the_first_row_in_the_same_direction() {
    let mut model = model(0);
    model.begin(APP.to_owned());
    model.show_way("needs".to_owned());
    model.start_here("/s/d-left-1.0".to_owned());

    assert_eq!(model.way(), "needs");
    assert_eq!(tree(&model), ["left", " lib"]);
}

#[test]
fn the_question_follows_the_reference_in_both_directions() {
    let mut model = model(0);
    let right = "/s/e-right-1.0";
    let pair = |from: &str, to: &str| Some((from.to_owned(), to.to_owned()));

    model.begin(LIB.to_owned());
    assert_eq!(model.pair_of(1), pair(right, LIB));
    assert_eq!(model.pair_of(0), None);

    model.begin(APP.to_owned());
    model.show_way("needs".to_owned());
    assert_eq!(model.pair_of(1), pair(APP, right));
}

/// As after `find_evidence`, without asking Nix.
fn answer(model: &mut DependenciesModel, row: usize, result: Result<String, ClosureError>) {
    model.asked = model.pair_of(row);
    let reply = model
        .request
        .pretend((), result.map_err(Unanswered::Failed));

    model.handle(DependenciesMsg::Evidence(reply));
    model.refresh();
}

#[test]
fn an_answer_stays_with_its_row() {
    let mut model = model(0);
    model.begin(LIB.to_owned());

    answer(&mut model, 1, Ok("lib/a.so".to_owned()));
    answer(&mut model, 2, Err(ClosureError::NoEvidence));

    assert_eq!(model.rows[1].evidence, "found");
    assert_eq!(model.rows[1].evidence_text, "lib/a.so");
    assert_eq!(model.rows[2].evidence, "failed");
    assert!(model.rows[2].evidence_text.contains("no file"));

    model.asked = model.pair_of(1);
    model.refresh();
    assert_eq!(model.rows[1].evidence, "asking");
    model.cancel_evidence();
    assert_eq!(model.rows[1].evidence, "found");
}
