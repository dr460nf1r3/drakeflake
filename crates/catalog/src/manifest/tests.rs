use super::*;

const PUBLISHED: &str = r#"{"format": 1, "channel": "nixos-unstable", "revision": "cdaea04",
  "generated": "2026-12-26T11:57:43Z", "components": 2909, "files": {
  "short": {"size": 2, "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"},
  "other": {"size": 3, "sha256": "28a2bd4614239757f24d53f1604ab2047a3856af16507d361bdf244191a4c110"},
  "abc": {"size": 3, "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}}"#;

#[test]
fn only_the_published_file_passes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file");
    fs::write(&path, "abc").unwrap();

    let manifest: Manifest = PUBLISHED.parse().unwrap();
    manifest.check("abc", &path).unwrap();

    for name in ["short", "other", "not listed"] {
        assert!(matches!(
            manifest.check(name, &path),
            Err(CatalogError::Mismatch(refused)) if refused == name
        ));
    }
}

#[test]
fn the_version_is_the_time_and_the_revision() {
    let version = |from: &str, to: &str| {
        let manifest: Manifest = PUBLISHED.replace(from, to).parse().unwrap();
        manifest.version
    };

    let published = version("", "");
    assert_eq!(published, version("2909", "2910"));
    assert_ne!(published, version("cdaea04", "cdaea05"));
    assert_ne!(published, version("11:57", "11:58"));
}

#[test]
fn an_unknown_format_is_named_whatever_else_it_holds() {
    let error = r#"{"format": 2, "lists": []}"#.parse::<Manifest>().unwrap_err();

    assert_eq!(
        error.to_string(),
        "The list of apps has the format 2, which this version of DrakeFlake cannot read."
    );
}

#[test]
fn a_page_that_is_no_manifest_is_refused() {
    for text in ["<html>", "{}", r#"{"format": 1}"#] {
        assert!(matches!(
            text.parse::<Manifest>(),
            Err(CatalogError::Manifest(_))
        ));
    }
}
