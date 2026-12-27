use super::*;

#[test]
fn format_names() {
    assert!(is_format_name("iso-installer"));
    assert!(is_format_name("qemu_efi"));
    assert!(!is_format_name("iso; rm"));
    assert!(!is_format_name(""));
}

#[test]
fn unknown_formats_are_refused_before_anything_runs() {
    let hub = super::super::test_support::hub_with(None);

    assert!(matches!(
        build_image(&hub, None, "iso;rm".to_owned()),
        Err(HubError::Invalid(reason)) if reason == "\"iso;rm\" is not an image format"
    ));
    assert!(!hub.operations().is_running());
}

#[cfg(target_os = "linux")]
#[test]
fn images_are_built_for_nixos_hosts_of_the_selected_flake() {
    let selected = Target {
        flake: "/etc/nixos".to_owned(),
        host: drakeflake_render::HostName::from("box"),
        kind: SystemKind::NixOs,
    };

    let hub = super::super::test_support::hub_with(Some(selected.clone()));

    assert_eq!(image_target(hub.session(), None).unwrap(), selected);
    assert_eq!(
        image_target(hub.session(), Some("installer")).unwrap(),
        Target {
            flake: "/etc/nixos".to_owned(),
            host: drakeflake_render::HostName::from("installer"),
            kind: SystemKind::NixOs,
        }
    );
    assert!(matches!(
        image_target(super::super::test_support::hub_with(None).session(), None),
        Err(HubError::NoTarget)
    ));

    let darwin = super::super::test_support::hub_with(Some(Target {
        kind: SystemKind::Darwin,
        ..Target::default()
    }));

    assert!(
        image_target(darwin.session(), None).is_err(),
        "a darwin host builds images"
    );
}

#[test]
fn only_a_missing_images_attribute_means_no_image_builder() {
    let missing = |attr: &str| FlakeError::MissingAttribute {
        attr: attr.to_owned(),
        output: format!("error: attribute '{attr}' missing"),
    };

    let builder = image_list_error(missing("images"));
    assert!(matches!(builder, ImageError::NoImageBuilder));
    assert!(
        builder
            .to_string()
            .starts_with("This NixOS has no image builder")
    );

    let other = image_list_error(missing("other"));
    assert!(matches!(other, ImageError::List(_)));
    assert_eq!(other.to_string(), "error: attribute 'other' missing");
    assert_eq!(
        image_list_error(FlakeError::Nix("error: images are broken".to_owned())).to_string(),
        "error: images are broken"
    );
}

#[test]
fn only_proven_formats_and_those_of_the_user_are_offered() {
    let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();

    assert_eq!(
        offered(ImageFormats {
            all: names(&["iso", "kexec", "lxc", "my-stick"]),
            own: names(&["lxc", "my-stick"]),
        }),
        ["iso", "lxc", "my-stick"]
    );
}
