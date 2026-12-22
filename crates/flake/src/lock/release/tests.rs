use super::*;

fn github(branch: Option<&str>) -> LockedInput {
    LockedInput {
        kind: InputKind::Github,
        pin_base: Some("github:NixOS/nixpkgs".to_owned()),
        reference: branch.map(str::to_owned),
        ..LockedInput::default()
    }
}

fn next_of(branch: &str) -> Option<String> {
    next_release(&github(Some(branch))).map(|(_, url)| url)
}

#[test]
fn a_release_branch_moves_half_a_year() {
    assert_eq!(
        next_of("nixos-25.11").as_deref(),
        Some("github:NixOS/nixpkgs/nixos-26.05")
    );
    assert_eq!(
        next_of("nixos-26.05-small").as_deref(),
        Some("github:NixOS/nixpkgs/nixos-26.11-small")
    );
    assert_eq!(
        next_of("release-25.11").as_deref(),
        Some("github:NixOS/nixpkgs/release-26.05")
    );
}

#[test]
fn a_channel_address_moves_too() {
    let channel = LockedInput {
        kind: InputKind::Tarball,
        remote: Some("https://channels.nixos.org/nixos-25.11/nixexprs.tar.xz".to_owned()),
        ..LockedInput::default()
    };

    assert_eq!(
        next_release(&channel),
        Some((
            "26.05".to_owned(),
            "https://channels.nixos.org/nixos-26.05/nixexprs.tar.xz".to_owned()
        ))
    );
}

#[test]
fn other_branches_have_no_next_release() {
    for branch in [
        "nixos-unstable",
        "v1-25.110",
        "feature-1.2.3",
        "x-25.07",
        "a-é25.11",
    ] {
        assert_eq!(next_of(branch), None, "{branch}");
    }

    assert_eq!(next_release(&github(None)), None);
}
