use std::path::PathBuf;

use drakeflake_flake::DeclaredSecret;
use drakeflake_sops::{Encrypted, Format};

use super::*;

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
            user: None,
            name: name.to_owned(),
            key: key.to_owned(),
            format: "yaml".to_owned(),
            path: format!("/run/secrets/{name}"),
            file: String::new(),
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

    let found = rows::search(&files, Some(&declared), "");
    let row = &found["rows"][0];

    assert_eq!(row["missing"], 1_i32);
    assert_eq!(row["secrets"][1]["missing"], true);
    assert_eq!(row["unused"], serde_json::json!(["old"]));
    assert_eq!(found["rows"][1]["secrets"], serde_json::json!([]));
}

#[test]
fn nothing_counts_as_unused_before_the_system_is_known_or_when_the_whole_file_is_taken() {
    let files = [file("a.yaml", Format::Yaml, &["wifi"])];

    let unknown = rows::search(&files, None, "");
    let whole = rows::search(&files, Some(&[secret("all", "", Some("a.yaml"))]), "");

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

    let found = rows::search(&[], Some(&declared), "");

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
        let found = rows::search(&files, Some(&declared), query);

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
    model.handle(SecretsMsg::Declared(Ok(vec![secret("wifi", "wifi", None)])));
    model.handle(shown("alpha"));
    assert!(model.declared.is_some());

    model.handle(shown("beta"));
    assert!(model.declared.is_none());
}
