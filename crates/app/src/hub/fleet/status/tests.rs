use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;

/// A row says why nobody asked the node, and the flake is described without colmena.
#[test]
fn a_status_has_the_refused_names_and_the_commit_of_the_flake() {
    let (_, context) = ScriptedRunner::start(|call: &Call| {
        Ok(success(if call.has_arg("rev-parse") {
            "4f2c1d0abc\n"
        } else {
            ""
        }))
    });

    let hub = Hub::with_context(context);
    let found = status_now(
        &hub,
        &hub.nix(),
        Path::new("/flake"),
        &remote(["web,db".to_owned()]),
        &|| Err(FleetProblem::Missing),
    );

    assert!(found.problem.is_none());
    assert_eq!(
        found.reach["web,db"],
        Reach::Failed(Escalation::NotInvolved, Some(REFUSED_NAME.to_owned()))
    );
    assert_eq!(
        found.flake,
        FlakeRevisions {
            commit: Some("4f2c1d0abc".to_owned()),
            dirty: Dirty::No,
            nixpkgs: None,
        }
    );
    assert!(found.checked_at > 0);
}

#[test]
fn flake_without_git_has_unknown_revisions() {
    let (_, context) = ScriptedRunner::start(|_| Ok(failure("fatal: not a git repository")));

    let revisions = flake_revisions(&context, Path::new("/flake"));

    assert_eq!(revisions, FlakeRevisions::default());
}

#[test]
fn the_status_bar_names_one_node_or_counts_them() {
    let alpha = remote(["alpha".to_owned()]);
    let both = remote(["alpha".to_owned(), "beta".to_owned()]);

    assert_eq!(checking_text(&alpha), "Checking the fleet node alpha…");
    assert_eq!(checking_text(&both), "Checking 2 fleet nodes…");
}
