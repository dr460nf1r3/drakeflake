use super::*;
use crate::route::Follows;

const MERGE: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";
const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn answered(answers: &[(Step, &str, bool)]) -> Tracked {
    Tracked {
        input: "nixpkgs".to_owned(),
        repo: Repo::nixpkgs(),
        number: 1,
        title: String::new(),
        base: "master".to_owned(),
        default_branch: "master".to_owned(),
        state: PullState::Merged(MERGE.parse().unwrap()),
        answers: answers
            .iter()
            .map(|(step, revision, contained)| {
                (
                    *step,
                    Answer {
                        branch: (*step == Step::Channel).then(|| "nixos-unstable".to_owned()),
                        revision: revision.parse().unwrap(),
                        contained: *contained,
                        at: 0,
                    },
                )
            })
            .collect(),
        checked_at: 0,
        announced: false,
    }
}

fn facts(locked: &str) -> Facts {
    Facts {
        follows: Follows::Branch("nixos-unstable".to_owned()),
        locked: Some(locked.parse().unwrap()),
        running: Some(OLD.parse().unwrap()),
    }
}

#[test]
fn an_update_is_all_that_is_missing_once_the_channel_has_it() {
    let channel_only = answered(&[(Step::Channel, NEW, true), (Step::Lock, OLD, false)]);

    assert!(channel_only.waits_for_update(&facts(OLD)));
    assert!(!answered(&[]).waits_for_update(&facts(OLD)));
}

#[test]
fn a_lock_that_went_back_is_no_longer_reached() {
    let pull = answered(&[
        (Step::Channel, NEW, true),
        (Step::Lock, NEW, true),
        (Step::Running, OLD, true),
    ]);

    assert!(pull.is_done(&facts(NEW)));
    assert!(!pull.is_done(&facts(OLD)));
}

#[test]
fn a_new_lock_is_unchecked_until_the_next_answer() {
    let before = answered(&[(Step::Channel, NEW, true), (Step::Lock, OLD, false)]);

    assert!(!before.is_unchecked(&facts(OLD)));
    assert!(before.is_unchecked(&facts(NEW)));
    assert!(!before.waits_for_update(&facts(NEW)));
}

#[test]
fn another_channel_has_not_reached_what_the_last_one_had() {
    let pull = answered(&[(Step::Channel, NEW, true), (Step::Lock, OLD, false)]);
    let switched = Facts {
        follows: Follows::Branch("nixos-unstable-small".to_owned()),
        ..facts(OLD)
    };

    assert!(pull.waits_for_update(&facts(OLD)));
    assert!(!pull.waits_for_update(&switched));
    assert_eq!(pull.arrival(&switched), None);
}

#[test]
fn an_answer_stored_without_a_branch_is_still_read() {
    let answer: Answer = serde_json::from_str(&format!(
        r#"{{"revision":"{NEW}","contained":true,"at":7}}"#
    ))
    .unwrap();

    assert_eq!(answer.branch, None);
}
