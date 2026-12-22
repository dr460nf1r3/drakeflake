use super::InputKind;

#[test]
fn kinds_keep_the_strings_of_the_lock_file() {
    for name in [
        "github",
        "gitlab",
        "sourcehut",
        "git",
        "path",
        "tarball",
        "file",
        "indirect",
        "follows",
        "mercurial",
        "",
    ] {
        let kind = InputKind::from(name);
        assert_eq!(kind.as_str(), name, "{name}");
        assert_eq!(kind.to_string(), name, "{name}");
        assert_eq!(serde_json::to_value(&kind).unwrap(), name, "{name}");
    }

    assert_eq!(
        InputKind::from("mercurial"),
        InputKind::Other("mercurial".to_owned())
    );
    assert_eq!(InputKind::from(""), InputKind::Untyped);
    assert_eq!(InputKind::default().as_str(), "");
    assert!(InputKind::Sourcehut.is_forge());
    assert!(!InputKind::Git.is_forge());
}

#[test]
fn kinds_deserialize_from_their_names() {
    let kinds: Vec<InputKind> = serde_json::from_str(r#"["github", "mercurial"]"#).unwrap();

    assert_eq!(
        kinds,
        [InputKind::Github, InputKind::Other("mercurial".to_owned())]
    );
}

#[test]
fn kinds_serialize_as_plain_strings() {
    let kinds = [
        InputKind::Untyped,
        InputKind::Github,
        InputKind::Follows("hm/nixpkgs".to_owned()),
        InputKind::Other("mercurial".to_owned()),
    ];

    assert_eq!(
        serde_json::to_string(&kinds).unwrap(),
        r#"["","github","follows","mercurial"]"#
    );
}
