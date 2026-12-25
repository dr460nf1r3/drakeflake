use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_state::{InputMode, ManagedOption, ManagedState};

use crate::ManagedStateExt as _;

fn expression(type_name: &str, input: &str) -> ManagedOption {
    ManagedOption {
        mode: InputMode::Expression,
        ..ManagedOption::typed(type_name, input)
    }
}

/// The whole text of the generated files with `input` for the file of a secret.
fn rendered(mode: LayoutMode, folder: Option<&str>, input: &str) -> String {
    let mut state = ManagedState::default();
    state.options.insert(
        "sops.secrets.wifi.sopsFile".into(),
        expression("absolute path", input),
    );

    let layout = LayoutConfig {
        mode,
        rules: Vec::new(),
    };

    let rendered = state.render_layout(&layout, folder).unwrap();

    // The state line repeats what was typed.
    let mut text = rendered.entry.lines().skip(5).collect::<String>();
    text.extend(rendered.parts.into_iter().map(|part| part.text));
    text
}

#[test]
fn a_relative_path_leads_to_the_same_file_from_every_part() {
    let cases = [
        (LayoutMode::Single, Some("drakeflake"), "./secrets/a.yaml"),
        (LayoutMode::Area, Some("drakeflake"), "../secrets/a.yaml"),
        (
            LayoutMode::AreaModule,
            Some("drakeflake"),
            "../../secrets/a.yaml",
        ),
        (LayoutMode::Area, None, "./secrets/a.yaml"),
        (LayoutMode::AreaModule, None, "../secrets/a.yaml"),
    ];

    for (mode, folder, expected) in cases {
        let text = rendered(mode, folder, "./secrets/a.yaml");
        assert!(
            text.contains(&format!("sopsFile = lib.mkOverride 90 ({expected});")),
            "{mode} {folder:?}: {text}"
        );
    }
}

#[test]
fn a_path_above_the_entry_gets_more_levels() {
    let text = rendered(LayoutMode::Area, Some("drakeflake"), "../a.yaml");
    assert!(text.contains("lib.mkOverride 90 (../../a.yaml);"), "{text}");
}

#[test]
fn a_path_inside_an_expression_leads_to_the_same_file() {
    let text = rendered(LayoutMode::Area, Some("drakeflake"), "[ ./a.yaml ]");
    assert!(text.contains("[ ../a.yaml ]"), "{text}");

    let single = rendered(LayoutMode::Single, Some("drakeflake"), "[ ./a.yaml ]");
    assert!(single.contains("[ ./a.yaml ]"), "{single}");
}

#[test]
fn an_empty_entry_never_overrides_the_entry_of_the_user() {
    let mut state = ManagedState::default();
    state
        .options
        .insert("sops.secrets.wifi".into(), expression("submodule", "{ }"));

    let text = state.render().unwrap();
    assert!(text.contains("sops.secrets.wifi = ({ });"), "{text}");
    assert!(!text.contains("mkOverride") && !text.contains("mkForce"));

    state.options.insert(
        "sops.secrets.wifi.owner".into(),
        ManagedOption::typed("string", "alice"),
    );

    let owned = state.render().unwrap();
    assert!(owned.contains("sops.secrets.wifi = ({ });"), "{owned}");
    assert!(
        owned.contains("sops.secrets.wifi.owner = lib.mkOverride 90 \"alice\";"),
        "{owned}"
    );
}
