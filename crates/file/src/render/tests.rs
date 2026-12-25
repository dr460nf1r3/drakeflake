use serde_json::json;

use super::*;

fn state() -> ManagedState {
    serde_json::from_value(json!({
        "options": {
            "programs.git.enable": { "type": "boolean", "input": "true", "host": "alpha" },
        },
        "packages": ["hello"],
    }))
    .unwrap()
}

fn rendered(kind: ModuleKind, layout: &LayoutConfig) -> Rendered {
    state()
        .render_module(layout, Some(DEFAULT_FOLDER), kind)
        .unwrap()
}

#[test]
fn a_home_gets_its_own_package_option_and_no_condition_on_the_host() {
    let single = LayoutConfig {
        mode: LayoutMode::Single,
        rules: Vec::new(),
    };

    let home = rendered(ModuleKind::Home, &single).entry;
    assert!(home.contains("home.packages ="), "{home}");
    assert!(home.contains("programs.git.enable ="), "{home}");
    assert!(!home.contains("networking.hostName"), "{home}");
    assert!(!home.contains("environment.systemPackages"), "{home}");

    let system = rendered(ModuleKind::System, &single).entry;
    assert!(system.contains("environment.systemPackages ="), "{system}");
    assert!(
        system.contains("networking.hostName == \"alpha\""),
        "{system}"
    );
}

#[test]
fn the_parts_of_a_home_are_named_after_its_areas() {
    let parts = rendered(ModuleKind::Home, &LayoutConfig::default()).parts;

    let names: Vec<_> = parts
        .iter()
        .map(|part| part.path.to_string_lossy().into_owned())
        .collect();

    assert_eq!(
        names,
        ["drakeflake/packages.nix", "drakeflake/programs/git.nix"]
    );
}
