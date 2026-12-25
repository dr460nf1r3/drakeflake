use drakeflake_config::LayoutConfig;
use drakeflake_state::ManagedState;

use crate::{ManagedStateExt as _, ModuleKind};

fn state(modules: &[&str]) -> ManagedState {
    ManagedState {
        flake_modules: modules.iter().map(|text| text.parse().unwrap()).collect(),
        ..ManagedState::default()
    }
}

fn rendered(modules: &[&str]) -> String {
    state(modules).render().unwrap()
}

#[test]
fn a_system_module_is_imported_from_the_inputs() {
    let text = rendered(&[
        "disko:nixosModules:default",
        "nixos-hardware:nixosModules:a b.c",
    ]);

    assert!(text.contains("{ config, inputs, lib, pkgs, ... }:"));
    assert!(text.contains(
        "  imports = [\n    inputs.disko.nixosModules.default\n    inputs.nixos-hardware.nixosModules.\"a b.c\"\n  ];\n"
    ));
}

#[test]
fn a_home_module_goes_to_every_user() {
    let text = rendered(&["sops-nix:homeModules:default"]);

    assert!(!text.contains("imports ="));
    assert!(
        text.contains("  home-manager.sharedModules = [ inputs.sops-nix.homeModules.default ];\n")
    );
}

#[test]
fn without_such_modules_the_head_stays_as_it_was() {
    assert!(rendered(&[]).contains("\n{ config, lib, pkgs, ... }:\n"));
}

#[test]
fn a_home_of_its_own_imports_a_home_module() {
    let rendered = state(&["sops-nix:homeModules:default"])
        .render_module(&LayoutConfig::default(), None, ModuleKind::Home)
        .unwrap();

    assert!(
        rendered
            .entry
            .contains("  imports = [\n    inputs.sops-nix.homeModules.default\n  ];\n"),
        "{}",
        rendered.entry
    );
}
