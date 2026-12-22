use super::*;
use crate::health::Health;
use crate::tests::update;

#[test]
fn only_web_links_from_the_lock_file_are_opened() {
    for (url, opened) in [
        ("https://github.com/NixOS/nixpkgs/compare/a...b", true),
        ("http://example.org", true),
        ("file:///etc/passwd", false),
        ("javascript:alert(1)", false),
        ("/home/user/.bashrc", false),
        (" https://example.org", false),
        ("http:/example.org", false),
        ("", false),
    ] {
        assert_eq!(is_web_link(url), opened, "{url:?}");
    }
}

#[test]
fn the_menu_lists_health_notes_and_inputs_with_their_links() {
    let state = State {
        updates: vec![
            update("nixpkgs", Some("https://cmp")),
            update("local", None),
        ],
        health: Health {
            staged: 1,
            ..Health::default()
        },
        ..State::default()
    };

    let MenuLines { notes, inputs } = menu_lines(&state);

    assert_eq!(notes, ["1 change staged in DrakeFlake, not applied"]);
    assert_eq!(
        inputs,
        [
            InputLine {
                label: "nixpkgs".to_owned(),
                link: Some("https://cmp".to_owned()),
            },
            InputLine {
                label: "local".to_owned(),
                link: None,
            },
        ]
    );
}
