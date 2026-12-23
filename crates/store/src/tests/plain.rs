use crate::plain::plain_text;

#[test]
fn markup_is_dropped_and_its_text_kept() {
    for (markdown, plain) in [
        (
            "use {command}`sftp` and {option}`a.b`.",
            "use sftp and a.b.",
        ),
        ("ünï {var}`ç`", "ünï ç"),
        (
            "the [AppStream *spec*](https://example.org/a_b)!",
            "the AppStream spec!",
        ),
        (
            "see [](#opt-services.nginx.enable)",
            "see services.nginx.enable",
        ),
        ("see <https://example.org>.", "see https://example.org."),
        ("the *leaf* of a **big** tree", "the leaf of a big tree"),
        ("``a `b` c`` and `*x*`", "a `b` c and *x*"),
    ] {
        assert_eq!(plain_text(markdown), plain, "{markdown}");
    }
}

#[test]
fn text_that_only_looks_like_markup_stays() {
    for text in [
        "{ a = 1; } {x}",
        "2 * 3 * 4",
        "a*b*c",
        "all *.nix and *.md files",
        "lists like [ 1 2 ] (or none)",
        "<name> and <drive>",
        "",
    ] {
        assert_eq!(plain_text(text), text);
    }

    assert_eq!(plain_text("{file}`unterminated"), "unterminated");
}
