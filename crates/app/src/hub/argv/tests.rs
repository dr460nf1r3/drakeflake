use std::path::Path;

use super::*;

#[test]
fn echoes_the_line_with_paths_as_text() {
    let args = [
        arg("build"),
        arg(Path::new("/tmp/out")),
        arg(String::from("x")),
    ];

    assert_eq!(echo(OsStr::new("nh"), &args), "$ nh build /tmp/out x");
    assert_eq!(echo(OsStr::new("nh"), &[]), "$ nh");

    let commit = [arg("commit"), arg("-m"), arg("it's two words"), arg("")];
    assert_eq!(
        echo(OsStr::new("git"), &commit),
        r"$ git commit -m 'it'\''s two words' ''"
    );
}

#[cfg(unix)]
#[test]
fn the_echo_replaces_bytes_that_are_not_utf8() {
    use std::os::unix::ffi::OsStringExt as _;

    let odd = OsString::from_vec(vec![b'a', 0xff]);

    assert_eq!(echo(OsStr::new("x"), &[odd]), "$ x 'a\u{fffd}'");
}
