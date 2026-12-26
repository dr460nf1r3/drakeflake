use super::*;

const SYSTEM: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-26.05";

#[test]
fn store_path_takes_a_system_path() {
    let path: StorePath = SYSTEM.parse().unwrap();

    assert_eq!(path.as_str(), SYSTEM);
}

#[test]
fn store_path_refuses_anything_else() {
    for bad in [
        "",
        "/nix/store/",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gie-x",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x/bin",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-..",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x y",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x'$(id)",
        "/tmp/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x",
        "relative/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x",
    ] {
        assert_eq!(bad.parse::<StorePath>(), Err(Refused), "{bad}");
    }
}

#[test]
fn node_name_refuses_selector_syntax() {
    for bad in [
        "", "-x", "a,b", "@web", "a*", "a?", "a[1]", "a b", "a\tb", "a\nb",
    ] {
        assert_eq!(bad.parse::<NodeName>(), Err(Refused), "{bad:?}");
    }
}

#[test]
fn selector_joins_checked_names() {
    let names: Vec<NodeName> = ["alpha", "beta-2", "gamma.lan"]
        .iter()
        .map(|name| name.parse().unwrap())
        .collect();

    assert_eq!(selector(&names), "alpha,beta-2,gamma.lan");
    assert_eq!(selector(&[]), "");
}
