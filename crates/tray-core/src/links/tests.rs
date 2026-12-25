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
