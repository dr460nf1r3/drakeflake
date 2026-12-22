use super::*;

fn address(repo: &str, number: u32) -> PullReference {
    PullReference::Address(repo.parse().unwrap(), number)
}

#[test]
fn a_reference_is_a_number_or_an_address() {
    for text in ["605218", " #605218 "] {
        assert_eq!(text.parse(), Ok(PullReference::Number(605_218)), "{text}");
    }

    for text in [
        "https://github.com/nix-community/home-manager/pull/8123",
        "https://github.com/nix-community/home-manager/pull/8123/files#diff-1",
        "github.com/nix-community/home-manager/pull/8123?w=1",
        "nix-community/home-manager#8123",
    ] {
        assert_eq!(
            text.parse(),
            Ok(address("nix-community/home-manager", 8123)),
            "{text}"
        );
    }
}

#[test]
fn a_hostile_or_foreign_reference_is_refused() {
    for text in [
        "",
        "0",
        "+5",
        "-5",
        "99999999999",
        "https://gitlab.com/a/b/pull/5",
        "https://github.com/a/b/issues/5",
        "https://github.com/a/b/c/pull/5",
        "https://github.com/../b/pull/5",
        "a/..#5",
        "-a/b#5",
        "a/b?x#5",
        "a b/c#5",
    ] {
        assert_eq!(
            text.parse::<PullReference>(),
            Err(BadReference::Pull),
            "{text}"
        );
    }
}

#[test]
fn repositories_are_compared_without_case() {
    let repo = Repo::from_web_url("https://github.com/nixos/NIXPKGS").unwrap();

    assert!(repo.is(&Repo::nixpkgs()));
    assert_eq!(Repo::from_web_url("https://gitlab.com/nixos/nixpkgs"), None);
}

#[test]
fn only_a_full_hash_is_a_commit() {
    let hash = "EB563106A6308E107A5880BBAEA2D52AF6327E20";

    assert_eq!(
        hash.parse::<Commit>().unwrap().as_str(),
        hash.to_ascii_lowercase()
    );
    assert_eq!("eb56310".parse::<Commit>(), Err(BadReference::Commit));
}

#[test]
fn a_branch_name_cannot_leave_the_address() {
    assert!(is_branch("nixos-26.11-small"));
    assert!(is_branch("feature/x_y"));

    for name in ["", "-x", "/x", "a..b", "a b", "a?b", "a#b", "a%2e"] {
        assert!(!is_branch(name), "{name}");
    }
}
