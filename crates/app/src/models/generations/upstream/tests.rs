use core::time::Duration;

use drakeflake_exec::testing::failure;
use drakeflake_git::{Checkout, Revision, Upstream};

use super::*;
use crate::hub::GenerationsMsg;
use crate::hub::gitsync::SyncMsg;
use crate::hub::test_support::{hub_with, local_target};
use crate::models::generations::GenerationsModel;
use crate::models::relay::{Relay, SystemNote};

fn on_main(upstream: Option<Upstream>) -> Head {
    Head::Branch {
        name: "main".to_owned(),
        upstream,
    }
}

fn origin(distance: Option<(usize, usize)>) -> Upstream {
    Upstream {
        name: "origin/main".to_owned(),
        distance: distance.map(|(ahead, behind)| Distance { ahead, behind }),
    }
}

fn followed(head: Head) -> Followed {
    let mut followed = Followed::default();
    let synced = Synced {
        checkout: Checkout {
            head,
            changed: 3,
            fetched: Some(UNIX_EPOCH + Duration::from_secs(1_750_000_000)),
            folder: "nix".to_owned(),
        },
        incoming: vec![Revision {
            hash: "0123456789abcdef".to_owned(),
            short: "0123456".to_owned(),
            date: 1_740_000_000,
            subject: "<b>new</b>".to_owned(),
        }],
    };

    followed.arrived(Followable::Repository(Ok(synced)), None);
    followed
}

#[test]
fn each_relation_to_the_upstream_has_its_own_state() {
    let cases = [
        (Head::Detached, "detached", 0_i32),
        (on_main(None), "local", 0_i32),
        (on_main(Some(origin(None))), "unfetched", 0_i32),
        (on_main(Some(origin(Some((0, 0))))), "same", 0_i32),
        (on_main(Some(origin(Some((2, 0))))), "ahead", 0_i32),
        (on_main(Some(origin(Some((0, 4))))), "behind", 4_i32),
        (on_main(Some(origin(Some((2, 4))))), "diverged", 4_i32),
    ];

    for (head, state, behind) in cases {
        let found = followed(head);
        assert_eq!(found.value()["state"], state);
        assert_eq!(found.behind(), behind, "{state}");
    }
}

#[test]
fn a_flake_without_a_repository_has_a_state_too() {
    let mut found = Followed::default();
    assert_eq!(found.value(), json!({ "state": "" }));

    found.arrived(Followable::NotLocal, None);
    assert_eq!(found.value(), json!({ "state": "remote" }));

    found.arrived(
        Followable::Repository(Err(RepositoryError::NoRepository)),
        None,
    );
    assert_eq!(found.value(), json!({ "state": "none" }));

    found.arrived(
        Followable::Repository(Err(RepositoryError::Refused(failure("")))),
        None,
    );
    assert_eq!(found.value()["state"], "error");
    assert_eq!(found.behind(), 0_i32);
}

#[test]
fn the_page_gets_the_branch_and_its_new_commits() {
    assert_eq!(
        followed(on_main(Some(origin(Some((0, 1)))))).value(),
        json!({
            "state": "behind",
            "branch": "main",
            "upstream": "origin/main",
            "ahead": 0_i32,
            "behind": 1_i32,
            "changed": 3_i32,
            "folder": "nix",
            "fetched": 1_750_000_000_i32,
            "commits": [
                { "short": "0123456", "subject": "<b>new</b>", "date": 1_740_000_000_i32 }
            ],
        })
    );
}

#[test]
fn a_problem_stays_with_its_flake() {
    let mut found = Followed::default();
    let alpha = || Some("/flakes/alpha".to_owned());
    found.arrived(Followable::NotLocal, alpha());
    found.stopped("Diverged.".to_owned());

    found.arrived(Followable::NotLocal, alpha());
    found.arrived(Followable::NotLocal, None);
    assert_eq!(found.problem(), "Diverged.");

    found.arrived(Followable::NotLocal, Some("/flakes/beta".to_owned()));
    assert_eq!(found.problem(), "");
}

#[test]
fn a_pull_loads_the_flake_again_and_a_failed_one_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let relay = std::sync::Arc::new(Relay::default());
    let mut model = GenerationsModel::new(
        hub_with(Some(local_target(dir.path()))),
        std::sync::Arc::clone(&relay),
    );

    model.handle(GenerationsMsg::Git(SyncMsg::Stopped(
        "Diverged.".to_owned(),
    )));
    assert_eq!(model.git_problem(), "Diverged.");
    assert_eq!(relay.system.take(), Vec::new());

    model.handle(GenerationsMsg::Git(SyncMsg::Pulled));
    assert_eq!(relay.system.take(), [SystemNote::Reload]);
}
