use super::*;
use crate::ManagedState;

#[test]
fn a_module_reads_back_from_its_text() {
    let module = FlakeModule {
        input: "sops-nix".to_owned(),
        kind: ModuleOutput::NixosModules,
        name: "a:b".to_owned(),
    };

    let text = "sops-nix:nixosModules:a:b";

    assert_eq!(module.to_string(), text);
    assert_eq!(text.parse(), Ok(module));
}

#[test]
fn names_that_could_leave_the_import_are_refused() {
    for text in [
        "",
        "a:nixosModules:",
        "a:packages:b",
        "a b:nixosModules:c",
        "-a:nixosModules:c",
        "a:nixosModules:b\nc",
    ] {
        assert_eq!(
            text.parse::<FlakeModule>(),
            Err(BadSource::Module),
            "{text:?}"
        );
    }
}

#[test]
fn an_empty_list_leaves_no_trace_in_the_state() {
    let empty = serde_json::to_string(&ManagedState::default()).unwrap();
    assert!(!empty.contains("flake_modules"));

    let mut state = ManagedState::default();
    state
        .flake_modules
        .insert("disko:nixosModules:default".parse().unwrap());

    let saved = serde_json::to_string(&state).unwrap();
    assert!(saved.contains(r#"{"input":"disko","kind":"nixosModules","name":"default"}"#));
    assert_eq!(serde_json::from_str::<ManagedState>(&saved).unwrap(), state);
    assert_eq!(state.len(), 1);

    let forged = saved.replace("\"disko\"", "\"a; b\"");
    serde_json::from_str::<ManagedState>(&forged).unwrap_err();
}
