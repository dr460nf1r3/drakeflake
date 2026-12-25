use drakeflake_flake::{Entries, EntryDefinition};

use super::listed;

#[test]
fn files_of_the_app_are_no_definitions_of_the_user() {
    let dir = tempfile::tempdir().unwrap();
    let own = dir.path().join("users.nix");
    let generated = dir.path().join("drakeflake.nix");
    std::fs::write(&own, "{\n  users.users.\"a.b\".home = \"/srv\";\n}\n").unwrap();
    std::fs::write(&generated, drakeflake_plan::HEADER).unwrap();

    let definition = |name: &str, file: &std::path::Path| EntryDefinition {
        name: name.to_owned(),
        file: file.to_str().unwrap().to_owned(),
        paths: vec![vec!["home".to_owned()]],
    };

    let found = Entries {
        names: vec!["root".to_owned(), "a.b".to_owned()],
        definitions: vec![
            definition("a.b", &own),
            definition("a.b", &generated),
            definition("bob", &generated),
        ],
        required: vec![vec!["ssl".to_owned(), "key file".to_owned()]],
    };

    let list = listed(&"users.users".into(), found, Some(dir.path()));

    let names: Vec<&str> = list
        .entries
        .iter()
        .map(|entry| entry.option.as_str())
        .collect();

    assert_eq!(
        names,
        ["users.users.\"a.b\"", "users.users.bob", "users.users.root"]
    );

    assert_eq!(list.entries[0].definitions.len(), 1);
    assert_eq!(list.entries[0].definitions[0].paths, ["home"]);
    assert!(list.entries[1].definitions.is_empty());
    assert_eq!(list.required, ["ssl.\"key file\""]);
}
