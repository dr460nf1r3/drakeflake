use super::*;

#[test]
fn the_part_closest_to_the_package_names_the_origin() {
    let origin = |chain: &[&str], in_system| Origin::of(chain.iter().copied(), in_system);

    assert_eq!(
        origin(
            &["nixos-system", "etc", "system-units", "unit-foo.service"],
            true
        ),
        Origin::Unit("foo.service".to_owned())
    );
    assert_eq!(
        origin(
            &[
                "nixos-system",
                "etc",
                "user-environment",
                "home-manager-path"
            ],
            true
        ),
        Origin::HomePackages
    );
    assert_eq!(origin(&["nixos-system", "etc"], true), Origin::System);
    assert_eq!(origin(&["user-environment"], false), Origin::Profile);
}
