mod recorded;

use core::convert::Infallible;

use drakeflake_closure::OlderStart;

use super::*;
use crate::hub::changeset::FileChange;
use crate::hub::generations::Generation;
use crate::hub::rescue::undo::Refusal;
use crate::hub::test_support::has_own_state;
use crate::hub::{HubError, Unanswered};

fn revision(hash: &str, subject: &str) -> Revision {
    Revision {
        hash: hash.to_owned(),
        short: hash.chars().take(7).collect(),
        date: 1_750_000_000,
        subject: subject.to_owned(),
    }
}

fn save(hash: &str, in_default: bool) -> ListedSave {
    ListedSave {
        commit: revision(hash, "DrakeFlake: 1 option"),
        body: "networking.hostName: unset → box".to_owned(),
        in_default,
    }
}

fn generation(id: u32) -> Generation {
    Generation {
        id,
        path: format!("/nix/var/nix/profiles/system-{id}-link").into(),
        date: Some(1_750_000_000),
        version: Some("26.11".to_owned()),
        kernel: Some("6.12.8".to_owned()),
        specialisations: Vec::new(),
        current: id == 42,
        running: id == 41,
        running_specialisation: None,
        booted: id == 41,
    }
}

fn found() -> Box<Rescue> {
    Box::new(Rescue {
        start: OlderStart {
            generation: 41,
            system: "/nix/store/one".into(),
            default_generation: 42,
            default_system: "/nix/store/two".into(),
        },
        asked: false,
        started: Some(generation(41)),
        default: Some(generation(42)),
        saves: vec![save("2222222222", true), save("1111111111", false)],
        others: vec![revision("3333333333", "by hand")],
        commits: Some(("0000000000".to_owned(), "2222222222".to_owned())),
    })
}

fn load(model: &mut RescueModel, found: Option<Box<Rescue>>) {
    let reply = model.loading.pretend::<_, Infallible>((), Ok(found));
    model.handle(RescueMsg::Loaded(reply));
}

fn reviewed(model: &mut RescueModel, commit: &str) {
    let review = Review {
        commits: vec![commit.to_owned()],
        files: vec![FileChange {
            file: "drakeflake.nix".to_owned(),
            before: "a\n".to_owned(),
            after: "b\n".to_owned(),
            diff: "-a\n+b\n".to_owned(),
        }],
    };

    let reply = model.reviewing.pretend((), Ok(review));
    model.handle(RescueMsg::Review(reply));
}

fn model() -> RescueModel {
    let mut model = RescueModel::default();
    load(&mut model, Some(found()));
    model
}

#[test]
fn the_page_gets_both_generations_and_the_saves() {
    let model = model();
    let state = model.state();

    assert!(model.active());
    assert_eq!(state["generation"], 41_i32);
    assert_eq!(state["default"]["id"], 42_i32);
    assert_eq!(state["saves"][0]["commit"]["short"], "2222222");
    assert_eq!(state["others"][0]["subject"], "by hand");
}

#[test]
fn the_saves_stay_after_the_older_generation_became_the_default() {
    let mut model = model();
    load(&mut model, None);

    assert!(!model.active());
    assert_eq!(model.state()["generation"], 41_i32);

    model.handle(RescueMsg::Reset);
    assert_eq!(model.state(), Value::Null);
}

#[test]
fn a_refused_undo_says_why() {
    let mut model = model();
    let refusal = Unanswered::Failed(Refusal::Uncommitted(vec!["flake.nix".to_owned()]));
    let reply = model.reviewing.pretend((), Err(refusal));
    model.handle(RescueMsg::Review(reply));

    assert!(model.refusal().contains("flake.nix"), "{}", model.refusal());
    assert_eq!(model.review(), json!([]));
}

#[test]
fn an_undo_needs_a_review() {
    let mut model = model();
    model.undo();
    assert_eq!(model.problem(), "");

    reviewed(&mut model, "2222222222");
    model.undo();
    assert_eq!(model.problem(), HubError::NoTarget.to_string());
    assert_eq!(model.review(), json!([]), "it is asked for once");
}

#[test]
fn an_ended_undo_tells_the_page_how() {
    let mut model = model();
    model.handle(RescueMsg::Undone(Err("It conflicts.".to_owned())));
    assert_eq!(model.problem(), "It conflicts.");
    assert!(!model.undone());

    model.handle(RescueMsg::Undone(Ok(())));
    assert!(model.undone());
}

#[test]
fn not_now_is_remembered_for_the_pair() {
    if !has_own_state(concat!(
        module_path!(),
        "::not_now_is_remembered_for_the_pair"
    )) {
        return;
    }

    // The log file makes this folder in the app.
    std::fs::create_dir_all(drakeflake_fs::state_dir().unwrap()).unwrap();

    let mut model = model();
    model.not_now();

    assert_eq!(model.state()["asked"], true);
    assert!(model.active(), "the notice of the page stays");
    assert!(found().start.was_asked());

    let mut other = found().start;
    other.default_system = "/nix/store/three".into();
    assert!(!other.was_asked());
}
