use crate::options::{OptionDecl, OptionIndex};

fn index(options: &[(&str, Option<&str>)]) -> OptionIndex {
    OptionIndex::from_entries(
        options
            .iter()
            .map(|(name, default)| OptionDecl {
                name: (*name).into(),
                default_text: default.map(ToOwned::to_owned),
                ..OptionDecl::default()
            })
            .collect(),
    )
}

fn found<'a>(index: &'a OptionIndex, attr: &str) -> Option<&'a str> {
    index.module_of("", attr).map(|entry| entry.name.as_str())
}

#[test]
fn the_default_package_proves_a_module() {
    let index = index(&[
        ("programs.kdeconnect.enable", None),
        (
            "programs.kdeconnect.package",
            Some("pkgs.kdePackages.kdeconnect-kde"),
        ),
        ("programs.steam.enable", None),
        ("programs.steam.package", Some("pkgs.steam")),
        ("services.tailscale.enable", None),
        ("services.tailscale.package", Some("pkgs.tailscale")),
    ]);

    assert_eq!(found(&index, "steam"), Some("programs.steam.enable"));
    assert_eq!(
        found(&index, "tailscale"),
        Some("services.tailscale.enable")
    );
    assert_eq!(
        found(&index, "kdePackages.kdeconnect-kde"),
        Some("programs.kdeconnect.enable")
    );
}

#[test]
fn a_weak_match_is_none() {
    let index = index(&[
        // The same name, but another package.
        ("services.gate.enable", None),
        ("services.gate.package", Some("pkgs.gate-server")),
        // Two modules run it, and neither is named like it.
        ("services.api.enable", None),
        ("services.api.package", Some("pkgs.nodejs")),
        ("services.web.enable", None),
        ("services.web.package", Some("pkgs.nodejs")),
        // Not a module of its own.
        ("services.web.proxy.enable", None),
        ("services.web.proxy.package", Some("pkgs.nginx")),
        ("programs.broken.package", Some("pkgs.broken")),
    ]);

    for attr in [
        "gate",
        "nodejs",
        "nginx",
        "broken",
        "python3Packages.gate",
        "web",
    ] {
        assert_eq!(found(&index, attr), None, "{attr}");
    }
}

#[test]
fn a_module_without_a_package_option_counts_by_its_name() {
    let index = index(&[
        ("programs.zsh.enable", None),
        ("services.git-daemon.enable", None),
        ("services.git-daemon.package", Some("pkgs.git")),
        ("programs.git.enable", None),
        ("programs.git.package", Some("pkgs.git")),
    ]);

    assert_eq!(found(&index, "zsh"), Some("programs.zsh.enable"));
    assert_eq!(found(&index, "git"), Some("programs.git.enable"));
    assert_eq!(found(&index, "python3Packages.zsh"), None);
}

#[test]
fn the_options_of_a_user_have_their_prefix() {
    let index = index(&[
        ("home-manager.users.alice.programs.git.enable", None),
        (
            "home-manager.users.alice.programs.git.package",
            Some("pkgs.git"),
        ),
    ]);

    let prefix = "home-manager.users.alice.";
    let module = index.module_of(prefix, "git").unwrap();
    assert_eq!(module.name, "home-manager.users.alice.programs.git.enable");
    assert_eq!(found(&index, "git"), None);
}
