use super::*;

const LOCKED: &str = "2222222222222222222222222222222222222222";
const RUNNING: &str = "3333333333333333333333333333333333333333";

fn github(name: &str, repo: &str, reference: Option<&str>) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        kind: InputKind::Github,
        reference: reference.map(str::to_owned),
        rev: Some(LOCKED.to_owned()),
        web_url: Some(format!("https://github.com/{repo}")),
        ..LockedInput::default()
    }
}

fn tarball(source: &str) -> LockedInput {
    LockedInput {
        name: "nixpkgs".to_owned(),
        kind: InputKind::Tarball,
        source: source.to_owned(),
        web_url: Some("https://github.com/NixOS/nixpkgs".to_owned()),
        ..LockedInput::default()
    }
}

fn branch(name: &str) -> Follows {
    Follows::Branch(name.to_owned())
}

#[test]
fn the_channel_comes_from_the_address() {
    assert_eq!(
        follows(&github("n", "NixOS/nixpkgs", Some("nixos-unstable"))),
        branch("nixos-unstable")
    );
    assert_eq!(follows(&github("h", "a/b", None)), Follows::DefaultBranch);

    for (address, expected) in [
        (
            "https://channels.nixos.org/nixos-26.11/nixexprs.tar.xz",
            branch("nixos-26.11"),
        ),
        (
            "https://nixos.org/channels/nixpkgs-unstable",
            branch("nixpkgs-unstable"),
        ),
        (
            "https://releases.nixos.org/nixos/26.11/nixos-26.11.1/nixexprs.tar.xz",
            Follows::Pinned,
        ),
        ("https://channels.nixos.org/../x", Follows::Pinned),
    ] {
        assert_eq!(follows(&tarball(address)), expected, "{address}");
    }
}

#[test]
fn a_fixed_revision_is_pinned() {
    let input = LockedInput {
        pin: Pin::Fixed(LOCKED.to_owned()),
        ..github("nixpkgs", "NixOS/nixpkgs", Some("nixos-unstable"))
    };

    assert_eq!(follows(&input), Follows::Pinned);
}

#[test]
fn only_github_inputs_are_offered() {
    let mut gitlab = github("lab", "a/b", None);
    gitlab.web_url = Some("https://gitlab.com/a/b".to_owned());
    let mut follower = github("follower", "a/b", None);
    follower.kind = InputKind::Follows("nixpkgs".to_owned());

    let sources = Sources::new(
        &[
            gitlab,
            follower,
            github("a-stable", "nixos/nixpkgs", Some("nixos-26.11")),
            github("nixpkgs", "NixOS/nixpkgs", Some("nixos-unstable")),
        ],
        None,
    );

    assert_eq!(sources.of_repo(&Repo::nixpkgs()), ["nixpkgs", "a-stable"]);
    assert_eq!(sources.iter().count(), 2);
}

#[test]
fn the_running_system_belongs_to_one_input() {
    let running: Commit = RUNNING.parse().unwrap();
    let runs = |inputs: &[LockedInput]| -> Vec<String> {
        Sources::new(inputs, Some(&running))
            .0
            .into_iter()
            .filter(|(_, source)| source.facts.running.is_some())
            .map(|(name, _)| name)
            .collect()
    };

    let stable = github("a-stable", "NixOS/nixpkgs", None);
    let unstable = github("z-unstable", "NixOS/nixpkgs", None);
    let main = github("nixpkgs", "NixOS/nixpkgs", None);

    assert_eq!(runs(&[stable.clone(), main]), ["nixpkgs"]);
    assert_eq!(runs(core::slice::from_ref(&stable)), ["a-stable"]);
    assert_eq!(runs(&[stable, unstable]), Vec::<String>::new());
}
