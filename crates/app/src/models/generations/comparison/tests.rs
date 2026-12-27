use std::collections::BTreeSet;

use super::*;

fn arrive(compared: &mut Compared, comparison: Comparison) {
    let reply = compared.request.pretend((), Ok(comparison));
    compared.arrived(reply);
}

pub fn compared() -> Compared {
    let part = |at: &[&str], before: Option<Value>, after: Option<Value>| DifferentPart {
        at: at.iter().map(|&key| key.to_owned()).collect(),
        before,
        after,
    };

    let mut compared = Compared::default();
    compared.revisions_arrived(Vec::new());
    arrive(
        &mut compared,
        Comparison {
            from: Side::Commit("4f2c".to_owned()),
            to: Side::Now,
            found: vec![Difference {
                name: "services.web".into(),
                kind: DifferenceKind::Changed,
                lines: vec![
                    part(&["hosts", "a"], Some(json!(80_i32)), Some(json!(81_i32))),
                    part(&[], None, Some(json!({ "_drakeflakeDrv": "git-2" }))),
                    part(&["old"], Some(json!(true)), None),
                ],
            }],
            unread: BTreeSet::from(["bob".into()]),
            skipped: 2,
        },
    );
    compared
}

#[test]
fn each_part_says_what_went_and_what_came() {
    let compared = compared();
    let value = compared.value();

    assert!(!compared.is_running());
    assert_eq!(value["from"], "4f2c");
    assert_eq!(value["to"], "now");
    assert_eq!(value["unread"], json!(["bob"]));
    assert_eq!(
        value["rows"][0]["lines"],
        json!(["hosts.a: 80 → 81", "+ «derivation git-2»", "old: − true"])
    );
}

#[test]
fn only_a_comparison_with_now_goes_out_of_date() {
    let mut compared = compared();
    assert_eq!(compared.value()["skipped"], 2_i32);

    compared.revisions_asked();
    assert!(compared.value().is_null());

    arrive(
        &mut compared,
        Comparison {
            from: Side::Commit("4f2c".to_owned()),
            to: Side::Commit("5a1b".to_owned()),
            found: Vec::new(),
            unread: BTreeSet::new(),
            skipped: 0,
        },
    );
    compared.revisions_asked();
    assert!(!compared.value().is_null());
}

#[test]
fn another_target_drops_the_comparison_and_the_commits() {
    let mut compared = compared();
    assert_eq!(
        compared.revisions(),
        json!({ "known": true, "commits": [] })
    );

    compared.reset();
    assert!(compared.value().is_null());
    assert_eq!(compared.revisions()["known"], false);
}
