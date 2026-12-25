use super::*;

const KINDS: [SystemKind; 2] = [SystemKind::NixOs, SystemKind::Darwin];

fn every_pair() -> impl Iterator<Item = (SystemKind, SystemKind)> {
    KINDS
        .into_iter()
        .flat_map(|kind| KINDS.into_iter().map(move |native| (kind, native)))
}

#[test]
fn saving_works_everywhere_and_everything_else_needs_the_same_platform() {
    for (kind, native) in every_pair() {
        let caps = Capabilities::of(kind, native);
        let case = format!("{kind:?} on {native:?}");

        assert_eq!(caps.native, kind == native, "{case}");
        assert_eq!(caps.apply.first(), Some(&Mode::Save), "{case}");

        if !caps.native {
            assert_eq!(caps.apply, [Mode::Save], "{case}");
            assert!(caps.review.is_empty() && caps.rebuild.is_empty(), "{case}");
            assert!(!caps.generations && !caps.images, "{case}");
        }
    }
}

#[test]
fn every_offered_mode_is_one_apply_runs() {
    for (kind, native) in every_pair() {
        let caps = Capabilities::of(kind, native);
        let case = format!("{kind:?} on {native:?}");

        for mode in caps
            .review
            .iter()
            .chain(caps.rebuild)
            .chain(caps.generation_modes)
        {
            assert!(caps.apply.contains(mode), "{case}: {mode:?}");
        }

        assert!(!caps.rebuild.contains(&Mode::Save), "{case}");
        assert!(!caps.review.contains(&Mode::Build), "{case}");
        assert_eq!(
            caps.generations,
            !caps.generation_modes.is_empty(),
            "{case}"
        );
    }
}

#[test]
fn only_nixos_builds_images_and_tests_without_switching() {
    for (kind, native) in every_pair() {
        let caps = Capabilities::of(kind, native);
        let full_nixos = kind == SystemKind::NixOs && native == SystemKind::NixOs;
        let case = format!("{kind:?} on {native:?}");

        assert_eq!(caps.images, full_nixos, "{case}");
        assert_eq!(
            Value::from(caps)["apps"],
            json!(kind == SystemKind::NixOs),
            "{case}"
        );
        assert_eq!(caps.specialisations(), kind == SystemKind::NixOs, "{case}");
        assert_eq!(caps.apply.contains(&Mode::Test), full_nixos, "{case}");
        assert_eq!(caps.apply.contains(&Mode::Boot), full_nixos, "{case}");
    }
}

#[test]
fn json_names_the_modes() {
    let json = Value::from(Capabilities::of(SystemKind::Darwin, SystemKind::Darwin));

    assert_eq!(json["apply"], json!(["save", "build", "switch"]));
    assert_eq!(json["native"], json!(true));
    assert_eq!(json["platform"], json!("darwin"));
    assert_eq!(json["default_flake"], json!("/etc/nix-darwin"));
    assert_eq!(json["generations"], json!(true));
    assert_eq!(json["generation_modes"], json!(["switch"]));
    assert_eq!(json["images"], json!(false));
}

#[test]
fn a_home_is_switched_by_its_user_and_never_booted() {
    let caps = Capabilities::at(SystemKind::Home, HomePlace::Here);

    assert_eq!(caps.apply, [Mode::Save, Mode::Build, Mode::Switch]);
    assert_eq!(caps.review, [Mode::Switch]);
    assert_eq!(caps.generation_modes, [Mode::Switch]);
    assert!(caps.native && caps.generations && !caps.images);
    assert!(!caps.whole_system() && !caps.specialisations());
}

#[test]
fn a_home_of_someone_else_can_only_be_saved() {
    let caps = Capabilities::at(SystemKind::Home, HomePlace::Elsewhere);

    assert_eq!(caps.apply, [Mode::Save]);
    assert!(!caps.native && !caps.generations && !caps.whole_system());
    assert!(caps.review.is_empty() && caps.rebuild.is_empty());
}

#[test]
fn the_place_of_a_home_says_nothing_about_a_system() {
    for kind in KINDS {
        assert_eq!(
            Capabilities::at(kind, HomePlace::Elsewhere),
            Capabilities::here(kind)
        );
        assert_eq!(
            Value::from(Capabilities::here(kind))["whole_system"],
            json!(true)
        );
    }

    let apps = |native| Value::from(Capabilities::of(SystemKind::Home, native))["apps"].clone();
    assert_eq!(apps(SystemKind::NixOs), json!(true));
    assert_eq!(apps(SystemKind::Darwin), json!(false));
}
