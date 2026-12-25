use drakeflake_store::OptionDecl;
use serde_json::{Value, json};

use super::values::{info, model as model_of};
use crate::hub::editor::Location;
use crate::hub::entries::{Definition, Entry, EntryList};
use crate::hub::{EvalError, OptionsMsg};
use crate::models::options::{OptionModel, View};

const EMPTY_SNAPSHOT: &str = "{}";

fn option(name: &str, type_name: &str) -> OptionDecl {
    OptionDecl {
        type_name: type_name.to_owned(),
        ..info(name, None)
    }
}

fn model() -> OptionModel {
    let mut options = vec![
        option("fileSystems", "attribute set of (submodule)"),
        option("fileSystems.<name>.device", "null or string"),
        option("fileSystems.<name>.fsType", "string"),
        option("nginx.hosts", "attribute set of (submodule)"),
        option("nginx.hosts.<name>.enableACME", "boolean"),
        option("nginx.hosts.<name>.extraConfig", "string"),
        option(
            "nginx.hosts.<name>.locations",
            "attribute set of (submodule)",
        ),
        option("nginx.hosts.<name>.locations.<name>.root", "string"),
        option("nginx.hosts.<name>.root", "string"),
        option("nginx.hosts.<name>.serverAliases", "list of string"),
        option("users.users", "attribute set of (submodule)"),
        option("users.users.<name>.hashedPasswordFile", "null or string"),
        option("users.users.<name>.home", "string"),
        option("users.users.<name>.initialPassword", "null or string"),
        option("users.users.<name>.isNormalUser", "boolean"),
        option("wifi.psk", "string"),
    ];

    for option in &mut options {
        if option.name.as_str() == "nginx.hosts.<name>.root" {
            option.example_text = Some("\"/srv\"".to_owned());
        }
    }

    model_of(View::Search, options, EMPTY_SNAPSHOT)
}

fn answer(model: &mut OptionModel, parent: &str, entries: &[(&str, &[&str])], required: &[&str]) {
    let round = model.entries.begin(&parent.into()).unwrap();

    let entries = entries
        .iter()
        .map(|(label, paths)| Entry {
            option: format!("{parent}.{label}").into(),
            label: (*label).to_owned(),
            definitions: vec![Definition {
                location: Location {
                    file: "/flake/a.nix".into(),
                    line: 3,
                    display: "a.nix".to_owned(),
                    local: true,
                },
                paths: paths.iter().map(|path| (*path).to_owned()).collect(),
            }],
        })
        .collect();

    model.handle(OptionsMsg::Entries {
        parent: parent.into(),
        round,
        result: Ok(EntryList {
            entries,
            required: required.iter().map(|path| (*path).to_owned()).collect(),
        }),
    });
}

fn grouped(fields: &Value) -> Vec<(&str, &str)> {
    fields
        .as_array()
        .unwrap()
        .iter()
        .map(|field| {
            (
                field["path"].as_str().unwrap(),
                field["group"].as_str().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_form_starts_with_what_is_needed_and_set() {
    let mut model = model();
    answer(
        &mut model,
        "nginx.hosts",
        &[
            ("beta", &["locations.\"/\".root", "root"]),
            ("gamma", &["serverAliases"]),
        ],
        &[],
    );

    let fields = model.entry_fields(
        "nginx.hosts.beta".into(),
        json!(["nginx.hosts.beta.extraConfig"]),
    );

    assert_eq!(
        grouped(&fields),
        [
            ("locations", "set"),
            ("root", "set"),
            ("extraConfig", "set"),
            ("serverAliases", "usual"),
            ("enableACME", "usual"),
        ]
    );
    assert_eq!(fields[0]["entries"], json!(true));
    assert_eq!(fields[1]["name"], "nginx.hosts.beta.root");
    assert_eq!(fields[1]["entries"], json!(false));
}

#[test]
fn users_and_file_systems_know_what_nixos_refuses() {
    let mut model = model();
    answer(&mut model, "fileSystems", &[], &["fsType", "a.nested"]);

    let mounts = model.entry_fields("fileSystems.\"/data\"".into(), Value::Null);
    assert_eq!(
        grouped(&mounts),
        [("device", "required"), ("fsType", "required")]
    );
    assert_eq!(mounts[0]["name"], "fileSystems.\"/data\".device");

    let user = model.entry_fields("users.users.alice".into(), Value::Null);
    assert_eq!(user[0]["path"], "isNormalUser");
    assert_eq!(user[0]["preset"], "true");
    assert_eq!(grouped(&user).last(), Some(&("initialPassword", "other")));
}

#[test]
fn an_option_of_an_entry_has_details_of_its_own() {
    let mut model = model();
    answer(&mut model, "users.users", &[("alice", &["home"])], &[]);

    let details = |name: &str| model.details(name.to_owned());

    let home = details("users.users.alice.home");
    assert_eq!(home["name"], "users.users.alice.home");
    assert_eq!(home["templated"], json!(false));
    assert_eq!(home["userFiles"], json!(["a.nix"]));
    assert_eq!(home["locations"][0]["line"], json!(3_u32));

    assert_eq!(
        details("users.users.alice.isNormalUser")["userFiles"],
        json!([])
    );
    assert_eq!(details("users.users.alice")["type"], "submodule");
    assert_eq!(details("users.users.alice")["templated"], json!(true));
    assert_eq!(details("users.users.<name>.home")["templated"], json!(true));
    assert_eq!(details("users.users.alice.nope"), json!({}));
}

#[test]
fn a_password_names_the_option_that_reads_a_file() {
    let model = model();
    let secret = |name: &str| model.details(name.to_owned())["secretFile"].clone();

    assert_eq!(
        secret("users.users.alice.initialPassword"),
        "hashedPasswordFile"
    );
    assert_eq!(secret("wifi.psk"), "");
    assert_eq!(secret("users.users.alice.home"), Value::Null);
    assert_eq!(secret("users.users.alice.hashedPasswordFile"), Value::Null);
}

#[test]
fn entries_stay_shown_while_newer_ones_are_missing() {
    let mut model = model();
    let state = |shown: &OptionModel| shown.entries("users.users".into())["state"].clone();
    let rows = |shown: &OptionModel| {
        shown.entries("users.users".into())["rows"]
            .as_array()
            .unwrap()
            .len()
    };

    assert_eq!(state(&model), "unknown");
    answer(&mut model, "users.users", &[("alice", &[])], &[]);
    assert_eq!((state(&model), rows(&model)), (json!("ready"), 1));

    model.handle(OptionsMsg::Snapshot(std::sync::Arc::default()));
    assert_eq!((state(&model), rows(&model)), (json!("unknown"), 1));

    let round = model.entries.begin(&"users.users".into()).unwrap();
    assert_eq!(state(&model), "loading");
    assert_eq!(model.entries.begin(&"users.users".into()), None);

    model.handle(OptionsMsg::Entries {
        parent: "users.users".into(),
        round,
        result: Err(EvalError::NoTarget),
    });
    assert_eq!((state(&model), rows(&model)), (json!("error"), 1));

    model.handle(OptionsMsg::Reset);
    assert_eq!((state(&model), rows(&model)), (json!("unknown"), 0));
}

#[test]
fn a_search_offers_the_name_inside_the_entry() {
    let mut model = model();
    model.search("users.users.alice.h".into());

    let names: Vec<&str> = model.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "users.users.alice.hashedPasswordFile",
            "users.users.alice.home"
        ]
    );
    assert_eq!(model.total(), 2_i32);
    assert!(model.rows[0].has_entries && !model.rows[0].read_only);
    assert_eq!(model.top_matches("users.users.alice.home", 5).total, 1);

    model.set_namespace("services".into());
    assert_eq!(model.total(), 0_i32);
}

#[test]
fn a_home_manager_search_works_without_the_user() {
    let mut model = model_of(
        View::Home,
        vec![
            option("home-manager.users.\"a.b\".accounts", "submodule"),
            option("home-manager.users.\"a.b\".mail.<name>.address", "string"),
        ],
        EMPTY_SNAPSHOT,
    );

    for query in ["mail.work.add", "home-manager.users.\"a.b\".mail.work.add"] {
        model.search(query.into());
        assert_eq!(
            model.rows[0].name,
            "home-manager.users.\"a.b\".mail.work.address"
        );
    }
}

#[test]
fn an_entry_that_does_not_exist_yet_has_no_value() {
    let mut model = model();
    model
        .evaluated
        .insert("nginx.hosts.beta.root".into(), Ok(Value::Null));

    let details = model.details("nginx.hosts.beta.root".into());
    assert_eq!(details["valueState"], "error");
    assert_eq!(details["valueInput"], Value::Null);
}

#[test]
fn an_entry_name_is_quoted_when_nix_needs_it() {
    let model = model();
    let name = |label: &str| model.entry_name("fileSystems".into(), label.into());

    assert_eq!(name("alice"), "fileSystems.alice");
    assert_eq!(name("/mnt/my data"), "fileSystems.\"/mnt/my data\"");
    assert_eq!(model.entry_parent("wifi.psk".into()), "");
}
