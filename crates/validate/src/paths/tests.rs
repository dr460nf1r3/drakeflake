use super::*;

#[test]
fn only_a_lone_literal_with_a_dot_is_a_relative_path() {
    assert_eq!(
        relative_path(" ../secrets/a.yaml "),
        Some("../secrets/a.yaml")
    );
    assert_eq!(relative_path("./a.yaml"), Some("./a.yaml"));

    for other in [
        "/etc/a.yaml",
        "secrets/a.yaml",
        "[ ./a.yaml ]",
        "./a + \"b\"",
        "./${name}.yaml",
        "\"./a.yaml\"",
        "./a.yaml # note",
        "",
    ] {
        assert_eq!(relative_path(other), None, "{other}");
    }
}

#[test]
fn every_relative_path_leads_to_the_same_file_from_another_folder() {
    let cases = [
        ("[ ./a.nix ../b.nix ]", "../", "[ ../a.nix ../../b.nix ]"),
        ("import sub/a.nix { }", "../", "import ../sub/a.nix { }"),
        ("./${name}.yaml", "../", "../${name}.yaml"),
        ("./a/${toString ./b}", "../", "../a/${toString ../b}"),
        ("toString ./.", "hosts/", "toString hosts/."),
        (
            "f \"./a ${./b}\" # ./c\n /etc/d ~/e <f>",
            "../",
            "f \"./a ${../b}\" # ./c\n /etc/d ~/e <f>",
        ),
    ];

    for (text, leading, expected) in cases {
        assert_eq!(paths_from(text, leading), expected);
    }

    assert!(matches!(paths_from("./a", ""), Cow::Borrowed("./a")));
    assert!(matches!(paths_from("{ }", "../"), Cow::Borrowed("{ }")));
}

#[test]
fn a_relative_path_is_found_anywhere_but_in_text() {
    assert!(has_relative_path("[ ./a.nix ]"));
    assert!(has_relative_path("builtins.readFile ./${name}"));
    assert!(!has_relative_path("[ \"./a.nix\" /etc/a.nix ]"));
}
