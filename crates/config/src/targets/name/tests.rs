use super::*;

#[test]
fn names_are_trimmed_and_checked() {
    let name: TargetName = "  My servers ".parse().unwrap();
    assert_eq!(name.as_str(), "My servers");

    for (text, error) in [
        ("  ", BadTargetName::Empty),
        ("a\nb", BadTargetName::ControlCharacter),
        (&"ü".repeat(41), BadTargetName::TooLong),
    ] {
        assert_eq!(text.parse::<TargetName>(), Err(error), "{text:?}");
    }

    "ü".repeat(40).parse::<TargetName>().unwrap();
}

#[test]
fn a_flake_names_its_target() {
    for (flake, name) in [
        ("/etc/nixos", "nixos"),
        ("/srv/infra/", "infra"),
        ("git+file:///srv/infra?ref=main", "infra"),
        ("github:owner/repo", "repo"),
        ("/", "System"),
        ("", "System"),
    ] {
        assert_eq!(TargetName::for_flake(flake).as_str(), name, "{flake:?}");
    }
}

#[test]
fn a_number_fits_into_a_long_name() {
    let long: TargetName = "x".repeat(40).parse().unwrap();

    assert_eq!(long.numbered(12).as_str(), format!("{} 12", "x".repeat(37)));
}
