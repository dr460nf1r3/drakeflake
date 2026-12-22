use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use super::file_url;

#[test]
fn file_urls_encode_what_a_url_would_read_differently() {
    assert_eq!(file_url(Path::new("/a/b.qml")), "file:///a/b.qml");
    assert_eq!(
        file_url(Path::new("/my docs/#1/100%?.png")),
        "file:///my%20docs/%231/100%25%3F.png"
    );
    assert_eq!(
        file_url(Path::new(OsStr::from_bytes(b"/caf\xc3\xa9/\xff"))),
        "file:///caf%C3%A9/%FF"
    );
}
