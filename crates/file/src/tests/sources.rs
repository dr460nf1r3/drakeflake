use drakeflake_config::LayoutConfig;
use drakeflake_exec::Context;
use drakeflake_state::{ManagedState, Origin, Pin, PinnedPackage};

use super::require_nix_instantiate;
use crate::*;

fn pin(digit: char) -> Pin {
    Pin {
        rev: digit.to_string().repeat(40).parse().unwrap(),
        hash: format!("sha256-{}=", digit.to_string().repeat(43))
            .parse()
            .unwrap(),
        date: 1,
    }
}

fn pinned() -> ManagedState {
    let mut state = ManagedState::default();
    state.packages.insert("vim".into());

    for (attr, origin, digit) in [
        ("hello", "pull:605218", 'a'),
        ("jq", "pull:605218", 'a'),
        ("kdePackages.kate", "channel:nixos-26.11", 'b'),
    ] {
        let origin: Origin = origin.parse().unwrap();
        state.sources.insert(origin.clone(), pin(digit));
        state
            .pinned
            .insert(attr.into(), PinnedPackage::new(origin, "why"));
    }

    state.modules.insert("lenovo/thinkpad/x1".parse().unwrap());
    state.sources.insert(Origin::Hardware, pin('c'));
    state
}

#[test]
fn a_source_is_fetched_once_and_its_packages_win() {
    let state = pinned();
    let text = state.render().unwrap();
    let rev = "a".repeat(40);

    assert!(text.contains(
        "[ pkgs.vim (lib.hiPrio pinned.pr-605218.hello) (lib.hiPrio pinned.pr-605218.jq) \
         (lib.hiPrio pinned.\"nixos-26.11\".kdePackages.kate) ]"
    ));
    assert_eq!(
        text.matches(&format!(
            "https://github.com/NixOS/nixpkgs/archive/{rev}.tar.gz"
        ))
        .count(),
        1
    );
    assert!(text.contains("(nixos-hardware + \"/lenovo/thinkpad/x1\")"));

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();
    assert_eq!(ManagedState::parse(&text).unwrap(), Some(state));
}

#[test]
fn a_split_layout_defines_the_sources_where_they_are_used() {
    let rendered = pinned()
        .render_layout(&LayoutConfig::default(), Some("drakeflake"))
        .unwrap();

    let packages = rendered
        .parts
        .iter()
        .find(|part| part.path.ends_with("packages.nix"))
        .unwrap();

    assert!(packages.text.contains("pinned = {"));
    assert!(!rendered.entry.contains("pinned = {"));
    assert!(rendered.entry.contains("nixos-hardware = "));
}

#[test]
fn a_package_without_its_source_is_reported() {
    let mut state = pinned();
    state.sources.remove(&Origin::Pull(605_218));
    state.sources.remove(&Origin::Hardware);
    assert_eq!(state.render().unwrap_err().len(), 1, "the module");

    state.modules.clear();
    assert_eq!(state.render().unwrap_err().len(), 2, "both packages");
}

#[test]
fn a_state_line_without_or_with_broken_sources_is_told_apart() {
    let old = "# drakeflake-state: {\"options\":{},\"packages\":[\"git\"]}\n";
    let state = ManagedState::parse(old).unwrap().unwrap();
    assert!(state.packages.contains("git"));
    assert!(
        !serde_json::to_string(&state).unwrap().contains("sources"),
        "a file without other sources looks as before"
    );

    let broken = "# drakeflake-state: {\"sources\":{\"pull:1\":{\"rev\":\"x\",\"hash\":\"y\",\"date\":1}}}\n";
    ManagedState::parse(broken).unwrap_err();
}

#[test]
fn a_specialisation_has_its_own_packages_and_no_sources() {
    let mut state = pinned();
    let plain = state.render().unwrap();

    // The state line of an edited file could claim one.
    let mut gaming = pinned();
    gaming.packages = ["mangohud".into()].into();
    state
        .specialisations
        .insert("gaming".parse().unwrap(), gaming);

    let text = state.render().unwrap();
    let (_, inner) = text.split_once("  specialisation.gaming").unwrap();
    assert!(inner.contains("environment.systemPackages = [ pkgs.mangohud ];"));
    assert!(!inner.contains("pinned"), "{inner}");
    assert_eq!(
        text.matches("fetchTarball").count(),
        plain.matches("fetchTarball").count()
    );

    require_nix_instantiate();
    check_syntax(&Context::system(), &text).unwrap();
}
