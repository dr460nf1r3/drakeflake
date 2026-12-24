use super::*;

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
fn a_started_window_gets_the_whole_request() {
    assert_eq!(variables(&OpenRequest::default()).count(), 0);

    let request = OpenRequest {
        section: Some(Section::Fleet),
        target: Some("Servers".to_owned()),
        specialisation: Some("gaming".to_owned()),
        token: Some("token".to_owned()),
    };

    assert_eq!(
        variables(&request).collect::<Vec<_>>(),
        [
            ("DRAKEFLAKE_SECTION", "fleet"),
            ("DRAKEFLAKE_TARGET", "Servers"),
            ("DRAKEFLAKE_SPECIALISATION", "gaming"),
            ("XDG_ACTIVATION_TOKEN", "token"),
        ]
    );
}
