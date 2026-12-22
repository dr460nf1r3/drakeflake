use super::*;

#[test]
fn file_uris_are_decoded() {
    assert_eq!(
        file_uri_path("file:///home/me/My%20Flake").as_deref(),
        Some(Path::new("/home/me/My Flake"))
    );
    assert_eq!(
        file_uri_path("file:///a%zzb").as_deref(),
        Some(Path::new("/a%zzb"))
    );
    assert_eq!(file_uri_path("https://example.org"), None);
}

#[test]
fn escapes_are_decoded_bytewise_and_broken_ones_kept() {
    for (uri, path) in [
        ("file:///caf%C3%A9", "/café"),
        ("file:///a%2Fb", "/a/b"),
        ("file:///A%2a%2A", "/A**"),
        ("file:///50%", "/50%"),
        ("file:///x%4", "/x%4"),
        ("file:///%%41", "/%A"),
        ("file://", ""),
    ] {
        assert_eq!(
            file_uri_path(uri).as_deref(),
            Some(Path::new(path)),
            "{uri}"
        );
    }

    assert_eq!(file_uri_path("FILE:///a"), None);
}

#[test]
fn paths_are_nul_terminated() {
    assert_eq!(nul_terminated(Path::new("/etc")), b"/etc\0".to_vec());
}

#[test]
fn an_answer_without_a_local_file_is_an_error() {
    assert_eq!(
        first_path(&["file:///home/me".to_owned()]).unwrap(),
        Path::new("/home/me")
    );
    assert!(matches!(first_path(&[]), Err(PortalError::NoFile)));

    let remote = first_path(&["sftp://host/x".to_owned()]).unwrap_err();
    assert!(matches!(&remote, PortalError::NotLocal(uri) if uri == "sftp://host/x"));
    assert_eq!(remote.to_string(), "not a local file: sftp://host/x");
}

#[test]
fn every_escaped_byte_decodes_to_itself() {
    use core::fmt::Write as _;
    use std::os::unix::ffi::OsStrExt as _;

    for byte in 1_u8..=u8::MAX {
        for path in [vec![b'/', byte], vec![b'/', byte, b'x', byte]] {
            let encoded = path.iter().fold(String::new(), |mut out, each| {
                write!(out, "%{each:02X}").unwrap();
                out
            });

            let lower = encoded.to_lowercase();

            for uri in [format!("file://{encoded}"), format!("file://{lower}")] {
                assert_eq!(
                    file_uri_path(&uri)
                        .as_deref()
                        .map(|decoded| decoded.as_os_str().as_bytes()),
                    Some(path.as_slice()),
                    "{uri}"
                );
            }
        }
    }
}
