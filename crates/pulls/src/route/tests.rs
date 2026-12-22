use super::*;

const LOCKED: &str = "23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";

fn facts(follows: Follows) -> Facts {
    Facts {
        follows,
        locked: Some(LOCKED.parse().unwrap()),
        running: None,
    }
}

fn nixpkgs(base: &str, follows: &str) -> (Vec<(Step, String)>, Option<Note>) {
    let route = Route::new(
        &Repo::nixpkgs(),
        base,
        "master",
        &facts(Follows::Branch(follows.to_owned())),
    );

    let branches = route
        .steps
        .into_iter()
        .filter_map(|(step, target)| match target {
            Target::Branch(name) => Some((step, name)),
            Target::Merge | Target::Commit(_) => None,
        })
        .collect();

    (branches, route.note)
}

#[test]
fn a_nixpkgs_change_passes_the_followed_channel() {
    assert_eq!(
        nixpkgs("master", "nixos-unstable"),
        (vec![(Step::Channel, "nixos-unstable".to_owned())], None)
    );
    assert_eq!(
        nixpkgs("release-26.11", "nixos-26.11"),
        (vec![(Step::Channel, "nixos-26.11".to_owned())], None)
    );
    assert_eq!(nixpkgs("master", "master"), (vec![], None));
}

#[test]
fn a_staging_merge_has_to_reach_the_main_branch_first() {
    assert_eq!(
        nixpkgs("staging", "nixos-unstable").0,
        [
            (Step::Main, "master".to_owned()),
            (Step::Channel, "nixos-unstable".to_owned())
        ]
    );
    assert_eq!(
        nixpkgs("staging-26.11", "nixos-26.11-small").0,
        [
            (Step::Main, "release-26.11".to_owned()),
            (Step::Channel, "nixos-26.11-small".to_owned())
        ]
    );
}

#[test]
fn another_release_never_arrives_by_an_update() {
    let (branches, note) = nixpkgs("release-26.05", "nixos-unstable");

    assert_eq!(branches, []);
    assert_eq!(note, Some(other_branch("release-26.05", "nixos-unstable")));
    assert!(nixpkgs("master", "nixos-26.11").1.is_some());
}

#[test]
fn another_input_goes_from_the_merge_to_the_lock() {
    let repo = "nix-community/home-manager".parse().unwrap();
    let steps = |follows| {
        let route = Route::new(&repo, "master", "master", &facts(follows));
        let steps: Vec<Step> = route.steps.into_iter().map(|(step, _)| step).collect();

        (steps, route.note)
    };

    assert_eq!(
        steps(Follows::DefaultBranch),
        (vec![Step::Merged, Step::Lock], None)
    );
    assert_eq!(
        steps(Follows::Branch("release-26.11".to_owned())).1,
        Some(other_branch("master", "release-26.11"))
    );
    assert_eq!(steps(Follows::Pinned).1, Some(Note::Pinned));
}
