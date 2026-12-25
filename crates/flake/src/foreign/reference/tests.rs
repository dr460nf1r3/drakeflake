use super::*;

fn parsed(text: &str) -> Option<String> {
    text.parse()
        .ok()
        .map(|reference: FlakeReference| reference.as_str().to_owned())
}

#[test]
fn the_page_of_a_repository_becomes_a_reference() {
    for (page, expected) in [
        ("https://github.com/Mic92/sops-nix", "github:Mic92/sops-nix"),
        (
            " https://github.com/Mic92/sops-nix/ ",
            "github:Mic92/sops-nix",
        ),
        (
            "https://github.com/Mic92/sops-nix.git",
            "github:Mic92/sops-nix",
        ),
        (
            "https://github.com/nix-community/home-manager/tree/release-26.05",
            "github:nix-community/home-manager/release-26.05",
        ),
        (
            "https://github.com/Mic92/sops-nix/blob/master/README.md#usage",
            "github:Mic92/sops-nix",
        ),
        ("https://gitlab.com/a/b/c", "gitlab:a%2Fb/c"),
        ("https://gitlab.com/a/b/-/tree/dev?ref=x", "gitlab:a/b/dev"),
    ] {
        assert_eq!(parsed(page).as_deref(), Some(expected), "{page}");
    }
}

#[test]
fn addresses_nix_knows_stay_as_they_are() {
    for text in [
        "github:Mic92/sops-nix",
        "git+https://example.org/a.git?ref=main",
        "https://example.org/a.tar.gz",
        "https://github.com/a/b/archive/main.tar.gz",
    ] {
        assert_eq!(parsed(text).as_deref(), Some(text));
    }
}

#[test]
fn anything_else_is_refused() {
    for text in [
        "",
        "nixpkgs",
        "--help",
        "/etc/nixos",
        "path:/etc/nixos",
        "git+file:///etc/nixos",
        "http://example.org/a.tar.gz",
        "https://example.org/a",
        "https://github.com/Mic92",
        "github:a/b#nixosModules",
        "github:a/b c",
        "github:a/${b}",
    ] {
        assert_eq!(parsed(text), None, "{text}");
    }
}

#[test]
fn the_name_is_that_of_the_repository() {
    for (text, expected) in [
        ("github:Mic92/sops-nix", "sops-nix"),
        ("github:nix-community/NixOS-WSL/main", "nixos-wsl"),
        (
            "git+https://example.org/x/my.flake.git?ref=main",
            "my-flake",
        ),
        ("https://example.org/a.tar.gz", "a"),
    ] {
        let reference: FlakeReference = text.parse().unwrap();
        assert_eq!(reference.suggested_name(), expected);
    }
}
