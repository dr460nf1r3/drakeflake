use super::super::parse_lock;
use super::*;

const REV: &str = "23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";

fn shared(name: &str, locked: &str, original: &str) -> Option<SharedNixpkgs> {
    let lock = format!(
        r#"{{ "nodes": {{
            "n": {{ "locked": {{ {locked} }}, "original": {{ {original} }} }},
            "root": {{ "inputs": {{ "{name}": "n" }} }}
        }}, "root": "root", "version": 7 }}"#
    );

    SharedNixpkgs::of(&parse_lock(&lock).unwrap())
}

fn github(name: &str, original: &str) -> Option<SharedNixpkgs> {
    let locked =
        format!(r#""type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "{REV}""#);

    shared(name, &locked, original)
}

fn urls(found: Option<SharedNixpkgs>) -> (String, String) {
    let SharedNixpkgs { url, locked } = found.unwrap();
    (url, locked)
}

#[test]
fn the_branch_stays_and_the_revision_is_locked() {
    let locked = format!("github:NixOS/nixpkgs/{REV}");
    let branch = r#""type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-26.11""#;
    let registry = r#""type": "indirect", "id": "nixpkgs", "ref": "nixos-26.11""#;
    let bare = r#""type": "github", "owner": "NixOS", "repo": "nixpkgs""#;

    for original in [branch, registry] {
        assert_eq!(
            urls(github("nixpkgs", original)),
            (
                "github:NixOS/nixpkgs/nixos-26.11".to_owned(),
                locked.clone()
            )
        );
    }

    assert_eq!(
        urls(github("nixpkgs", bare)),
        ("github:NixOS/nixpkgs".to_owned(), locked.clone())
    );

    let pinned = format!("{bare}, \"rev\": \"{REV}\"");
    assert_eq!(urls(github("nixpkgs", &pinned)), (locked.clone(), locked));
}

#[test]
fn a_channel_is_locked_to_its_release() {
    let release = "https://releases.nixos.org/nixos/unstable/x/nixexprs.tar.xz";
    let channel = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";

    let found = shared(
        "nixpkgs",
        &format!(r#""type": "tarball", "url": "{release}""#),
        &format!(r#""type": "tarball", "url": "{channel}""#),
    );

    assert_eq!(urls(found), (channel.to_owned(), release.to_owned()));
}

#[test]
fn a_local_or_differently_named_nixpkgs_is_not_shared() {
    let path = r#""type": "path", "path": "/home/alice/nixpkgs""#;

    assert_eq!(shared("nixpkgs", path, path), None);
    assert_eq!(github("stable", r#""type": "github""#), None);
    assert_eq!(SharedNixpkgs::of(&[]), None);
}
