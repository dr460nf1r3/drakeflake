mod declare;
mod usage;

use std::path::PathBuf;

use drakeflake_flake::{DeclaredSecret, SystemKind};
use drakeflake_sops::{Encrypted, Format};

use super::*;
use crate::hub::test_support::hub_with;

fn file(name: &str, format: Format, keys: &[&str]) -> SecretFile {
    SecretFile {
        path: PathBuf::from("/flake").join(name),
        name: name.to_owned(),
        encrypted: Encrypted {
            format,
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            recipients: Vec::new(),
            modified: String::new(),
        },
        untracked: false,
    }
}

fn secret(name: &str, key: &str, file: Option<&str>) -> PlacedSecret {
    PlacedSecret {
        secret: DeclaredSecret {
            name: name.to_owned(),
            key: key.to_owned(),
            format: "yaml".to_owned(),
            path: format!("/run/secrets/{name}"),
            ..DeclaredSecret::default()
        },
        file: file.map(|file| PathBuf::from("/flake").join(file)),
    }
}

#[test]
fn secrets_belong_to_their_file_and_a_missing_key_is_counted() {
    let files = [
        file("a.yaml", Format::Yaml, &["wifi/home", "old"]),
        file("b.yaml", Format::Yaml, &["borg"]),
    ];

    let declared = [
        secret("wifi", "wifi/home", Some("a.yaml")),
        secret("vpn", "vpn", Some("a.yaml")),
    ];

    let found = rows::search(&files, Some(&declared), &Planned::default(), "");
    let row = &found["rows"][0];

    assert_eq!(row["missing"], 1_i32);
    assert_eq!(row["secrets"][1]["missing"], true);
    assert_eq!(row["unused"], serde_json::json!(["old"]));
    assert_eq!(found["rows"][1]["secrets"], serde_json::json!([]));
}

#[test]
fn nothing_counts_as_unused_before_the_system_is_known_or_when_the_whole_file_is_taken() {
    let files = [file("a.yaml", Format::Yaml, &["wifi"])];

    let unknown = rows::search(&files, None, &Planned::default(), "");
    let whole = rows::search(
        &files,
        Some(&[secret("all", "", Some("a.yaml"))]),
        &Planned::default(),
        "",
    );

    for found in [unknown, whole] {
        assert_eq!(found["rows"][0]["unused"], serde_json::json!([]));
        assert_eq!(found["rows"][0]["missing"], 0_i32);
    }
}

#[test]
fn a_secret_of_a_plain_file_is_told_from_one_of_another_flake() {
    let declared = [
        secret("plain", "x", Some("plain.yaml")),
        secret("shared", "x", None),
    ];

    let found = rows::search(&[], Some(&declared), &Planned::default(), "");

    assert_eq!(found["elsewhere"][0]["plain"], true);
    assert_eq!(found["elsewhere"][1]["plain"], false);
}

#[test]
fn a_search_looks_at_files_keys_and_secrets() {
    let files = [
        file("a.yaml", Format::Yaml, &["Borg"]),
        file("b.yaml", Format::Yaml, &["x"]),
    ];

    let declared = [secret("mail", "x", Some("b.yaml"))];

    for (query, name) in [("borg", "a.yaml"), ("mail", "b.yaml"), ("a.y", "a.yaml")] {
        let found = rows::search(&files, Some(&declared), &Planned::default(), query);

        assert_eq!(found["rows"].as_array().unwrap().len(), 1, "{query}");
        assert_eq!(found["rows"][0]["name"], name);
    }
}

#[test]
fn another_host_starts_without_the_secrets_of_the_last_one() {
    let mut model = SecretsModel::default();
    let shown = |host: &str| SecretsMsg::Files {
        target: Some(Target {
            host: host.into(),
            ..Target::default()
        }),
        files: Vec::new(),
        has_rules: true,
    };

    model.handle(shown("alpha"));
    model.handle(SecretsMsg::Declared(Ok(Box::default())));
    model.handle(shown("alpha"));
    assert!(model.declared.is_some());

    model.handle(shown("beta"));
    assert!(model.declared.is_none());
}

#[test]
fn a_secret_of_an_env_or_ini_file_is_the_whole_file() {
    for (name, format, declared) in [
        ("app.env", Format::Dotenv, "dotenv"),
        ("app.ini", Format::Ini, "ini"),
    ] {
        let files = [file(name, format, &["DB_PASSWORD"])];
        let mut placed = secret("app", "app", Some(name));
        declared.clone_into(&mut placed.secret.format);

        let found = rows::search(&files, Some(&[placed]), &Planned::default(), "");

        assert_eq!(found["rows"][0]["missing"], 0_i32, "{name}");
        assert_eq!(found["rows"][0]["unused"], serde_json::json!([]), "{name}");
    }
}

#[test]
fn an_option_of_a_home_on_its_own_takes_no_secret() {
    let takes = |kind| {
        let hub = hub_with(Some(Target {
            kind,
            ..Target::default()
        }));

        SecretsModel::new(hub).takes("services.x.passwordFile".into())
    };

    assert!(takes(SystemKind::NixOs));
    assert!(!takes(SystemKind::Home));
}

#[test]
fn another_target_ends_the_reading_and_drops_the_files() {
    let mut model = SecretsModel::default();
    model.load();
    model.handle(SecretsMsg::Files {
        target: Some(Target::default()),
        files: Vec::new(),
        has_rules: true,
    });

    model.handle(SecretsMsg::Reset);

    assert!(!model.ready());
    assert!(!model.reading());
    assert!(!model.has_rules());
}

#[test]
fn reading_ends_when_no_system_is_loaded_yet() {
    let mut model = SecretsModel::default();
    model.load();
    assert!(model.reading());

    while model.reading() {
        let messages = model
            .hub
            .mail()
            .secrets
            .wait_take(core::time::Duration::from_secs(10));

        assert!(!messages.is_empty(), "the reading never ended");

        for message in messages {
            model.handle(message);
        }
    }

    assert!(model.declared.is_none());
}
