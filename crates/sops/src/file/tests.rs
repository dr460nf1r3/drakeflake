use super::*;

const AGE: &str = "age19g26qk8e77nnvz7e98vh6tp7tqk0a3kqkq9axpreh8fxaf7tqvss46gd47";

fn parse(name: &str, text: &str) -> Encrypted {
    Encrypted::parse(Path::new(name), text).unwrap()
}

#[test]
fn every_format_of_sops_shows_its_keys_and_recipients() {
    let cases = [
        (
            "a.yaml",
            include_str!("../../tests/files/a.yaml"),
            Format::Yaml,
            vec!["wifi/home", "borg", "odd key"],
        ),
        (
            "b.json",
            include_str!("../../tests/files/b.json"),
            Format::Json,
            vec!["token", "db/pass"],
        ),
        (
            "c.env",
            include_str!("../../tests/files/c.env"),
            Format::Dotenv,
            vec!["A", "B"],
        ),
        (
            "d.ini",
            include_str!("../../tests/files/d.ini"),
            Format::Ini,
            vec!["s/k"],
        ),
        (
            "e.bin",
            include_str!("../../tests/files/e.bin"),
            Format::Binary,
            vec![],
        ),
    ];

    for (name, text, format, mut keys) in cases {
        let mut file = parse(name, text);
        file.keys.sort();
        keys.sort_unstable();

        assert_eq!(file.format, format, "{name}");
        assert_eq!(file.keys, keys, "{name}");
        assert_eq!(file.recipients, [AGE], "{name}");
        assert!(file.modified.starts_with("20"), "{name}");
    }
}

#[test]
fn recipients_of_key_groups_and_other_services_are_found() {
    let file = parse(
        "x.json",
        r#"{ "a": "ENC[AES256_GCM,data:x]", "sops": {
            "lastmodified": "2026-01-01T00:00:00Z",
            "key_groups": [ { "pgp": [ { "fp": "ABCD", "enc": "x" } ] }, { "kms": [ { "arn": "arn:aws:kms:x" } ] } ]
        } }"#,
    );

    assert_eq!(file.recipients, ["ABCD", "arn:aws:kms:x"]);
}

#[test]
fn files_that_are_not_encrypted_are_left_out() {
    for text in [
        "wifi: plain\n",
        "sops:\n  lastmodified: x\n",
        "note: ENC[AES256_GCM,data:x]\n",
        "a: [ENC[AES256_GCM,\n",
    ] {
        assert_eq!(Encrypted::parse(Path::new("x.yaml"), text), None, "{text}");
    }
}
