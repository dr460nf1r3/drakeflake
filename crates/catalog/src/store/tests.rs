use std::io::Write as _;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_request::RequestError;
use flate2::Compression;
use flate2::write::GzEncoder;
use tempfile::TempDir;

use super::*;

/// The folder holds nothing but the store.
struct Fixture {
    root: TempDir,
    store: Store,
}

impl Fixture {
    fn downloaded() -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = Store::at(root.path().join("apps"));
        assert!(store.load(&Languages::default()).unwrap().is_none());

        store
            .download(&upstream("First", "\"1\""), &Languages::default())
            .unwrap();

        Self { root, store }
    }

    fn names(&self, tags: &[String]) -> Vec<String> {
        let entries = fs::read_dir(self.root.path()).unwrap();
        let left: Vec<_> = entries.map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(left, ["apps"]);

        let catalog = self.store.load(&Languages::new(tags)).unwrap().unwrap();
        catalog.apps.into_iter().map(|app| app.name).collect()
    }
}

fn packed(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

fn icons_archive() -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(8);
    header.set_path("a.png").unwrap();
    header.set_cksum();
    builder
        .append(&header, b"\x89PNG\r\n\x1a\n".as_slice())
        .unwrap();

    packed(&builder.into_inner().unwrap())
}

fn list(name: &str) -> Vec<u8> {
    let text = format!(
        r#"<components time="2026-02-19T09:15:59Z">
        <component type="desktop-application"><id>a</id><name>{name}</name>
        <name xml:lang="de">Deutsch</name><pkgname>a</pkgname>
        <icon type="cached" width="64">a.png</icon></component>
        <component type="desktop-application"><id>b</id><name>B</name><pkgname>b</pkgname>
        <icon type="cached" width="64">missing.png</icon></component></components>"#
    );

    packed(text.as_bytes())
}

/// Answers like `curl` for a list with this app and version tag.
fn upstream(name: &'static str, tag: &'static str) -> Context {
    let (_runner, exec) = ScriptedRunner::start(move |call: &Call| {
        let url = call.args.last().unwrap().to_str().unwrap();

        match call.arg_after("-o") {
            None => assert!(call.has_arg("-I")),
            Some(file) if url.ends_with(source::LIST) => fs::write(file, list(name)).unwrap(),
            Some(file) => fs::write(file, icons_archive()).unwrap(),
        }

        Ok(success(&format!("200 {tag}")))
    });

    exec
}

#[test]
fn a_download_is_kept_and_read_again_in_another_language() {
    let kept = Fixture::downloaded();
    let catalog = kept.store.load(&Languages::default()).unwrap().unwrap();
    assert_eq!(catalog.built, "2026-02-19T09:15:59Z");

    let icons: Vec<_> = catalog.apps.iter().map(|app| app.icon.as_deref()).collect();
    assert_eq!(icons, [None, Some("a.png")]);
    assert!(kept.store.icons().join("a.png").is_file());

    assert_eq!(kept.names(&["de".to_owned()]), ["B", "Deutsch"]);
    assert_eq!(kept.names(&[]), ["B", "First"]);
}

#[test]
fn only_another_version_is_newer_and_replaces_the_stored_one() {
    let kept = Fixture::downloaded();
    let second = upstream("Second", "\"2\"");

    assert!(!kept.store.has_newer(&upstream("First", "\"1\"")).unwrap());
    assert!(kept.store.has_newer(&second).unwrap());

    kept.store.download(&second, &Languages::default()).unwrap();
    assert_eq!(kept.names(&[]), ["B", "Second"]);
}

#[test]
fn a_failed_download_leaves_the_stored_list() {
    let kept = Fixture::downloaded();

    let refused = |reply| {
        let (_runner, exec) = ScriptedRunner::answering(vec![Ok(reply)]);

        kept.store
            .download(&exec, &Languages::default())
            .unwrap_err()
    };

    assert!(matches!(
        refused(failure("curl: (6) Could not resolve host")),
        CatalogError::Request(RequestError::Failed(line)) if line == "curl: (6) Could not resolve host"
    ));
    assert!(matches!(
        refused(success("404 ")),
        CatalogError::Status(404)
    ));
    assert_eq!(kept.names(&[]), ["B", "First"]);
}

#[test]
fn a_server_without_version_tags_still_serves_the_list() {
    let kept = Fixture::downloaded();
    let untagged = upstream("Second", "");

    assert!(!kept.store.has_newer(&untagged).unwrap());

    kept.store
        .download(&untagged, &Languages::default())
        .unwrap();
    assert_eq!(kept.names(&[]), ["B", "Second"]);
}
