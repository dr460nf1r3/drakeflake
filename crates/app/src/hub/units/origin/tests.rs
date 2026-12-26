use drakeflake_evaluate::Fresh;

use super::*;
use crate::hub::test_support::fresh;

fn names(found: &[Setting]) -> Vec<&str> {
    found.iter().map(|setting| setting.name.as_str()).collect()
}

#[test]
fn the_options_of_the_same_module_are_found() {
    let index: Fresh<OptionIndex> = fresh(
        r#"{
            "services.openssh.enable": {"description": "", "type": "boolean", "declarations": ["nixos/modules/services/networking/ssh/sshd.nix"], "readOnly": false},
            "services.openssh.ports": {"description": "", "type": "list", "declarations": ["nixos/modules/services/networking/ssh/sshd.nix"], "readOnly": false},
            "services.other.enable": {"description": "", "type": "boolean", "declarations": ["nixos/modules/services/other.nix"], "readOnly": false}
        }"#,
    );

    let found = options_of(
        &index.into_parsed(),
        &["/nix/store/x-source/nixos/modules/services/networking/ssh/sshd.nix"],
    );

    assert_eq!(
        found.iter().map(OptionName::as_str).collect::<Vec<_>>(),
        ["services.openssh.enable", "services.openssh.ports"]
    );
}

#[test]
fn a_module_is_compared_by_its_place() {
    let module = "/nix/store/x-source/modules/programs/git.nix";

    assert!(is_same_module(
        "<home-manager/modules/programs/git.nix>",
        module
    ));
    assert!(is_same_module(module, module));
    assert!(!is_same_module("nixos/modules/git.nix", module));
    assert!(!is_same_module("/flake/a.nix", "/flake/b.nix"));
}

#[test]
fn what_is_turned_on_comes_first() {
    let all = ["a.enable", "a.package", "b.enable"].map(OptionName::from);

    let (found, more) = settings(all.to_vec(), |switches| {
        assert_eq!(switches.len(), 2, "only switches are evaluated");
        vec![Some(false), Some(true)]
    });

    assert_eq!(names(&found), ["b.enable", "a.enable", "a.package"]);
    assert_eq!(found[2].on, None);
    assert_eq!(more, 0);
}

#[test]
fn a_large_module_is_cut_and_counted() {
    let all: Vec<OptionName> = (0_i32..20_i32)
        .map(|number| OptionName::from(format!("a.option{number}")))
        .collect();

    let (found, more) = settings(all, |_| unreachable!("nothing to evaluate"));

    assert_eq!((found.len(), more), (MAX_SETTINGS, 20 - MAX_SETTINGS));
}

#[test]
fn a_unit_without_a_definition_or_a_file_comes_from_elsewhere() {
    assert_eq!(Origin::of_file(None).source, Source::Elsewhere);
    assert_eq!(
        Origin::of_file(Some(Path::new("/run/systemd/generator/x.service"))).source,
        Source::Elsewhere
    );
}
