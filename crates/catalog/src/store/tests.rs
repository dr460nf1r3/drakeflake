use std::io::Write as _;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_request::RequestError;
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::manifest::sha256;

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
            .download(&upstream("First", "1"), &Languages::default())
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
        <icon type="cached" width="64">a.png</icon><icon type="stock">a</icon></component>
        <component type="desktop-application"><id>b</id><name>B</name><pkgname>b</pkgname>
        <icon type="cached" width="64">missing.png</icon></component></components>"#
    );

    packed(text.as_bytes())
}

fn manifest(list: &[u8], icons: &[u8], generated: &str) -> String {
    let file = |bytes: &[u8]| json!({"size": bytes.len(), "sha256": sha256(bytes)});

    json!({"format": 1, "revision": "cdaea04", "generated": generated, "files": {
        source::LIST: file(list), source::ICONS: file(icons),
    }})
    .to_string()
}

/// Answers like `curl` for a list with this app and time.
fn upstream(name: &str, generated: &str) -> Context {
    let (list, icons) = (list(name), icons_archive());

    serving(manifest(&list, &icons, generated), list, icons)
}

fn serving(manifest: String, list: Vec<u8>, icons: Vec<u8>) -> Context {
    let (_runner, exec) = ScriptedRunner::start(move |call: &Call| {
        let url = call.args.last().unwrap().to_str().unwrap();
        assert!(call.has_arg("--location"));

        let Some(file) = call.arg_after("-o") else {
            assert!(url.ends_with(source::MANIFEST));
            return Ok(success(&format!("{manifest}\n200")));
        };

        let is_list = url.ends_with(source::LIST);
        fs::write(file, if is_list { &list } else { &icons }).unwrap();
        Ok(success("200"))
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
    let second = upstream("Second", "2");

    assert!(!kept.store.has_newer(&upstream("First", "1")).unwrap());
    assert!(kept.store.has_newer(&second).unwrap());

    kept.store.download(&second, &Languages::default()).unwrap();
    assert_eq!(kept.names(&[]), ["B", "Second"]);
}

#[test]
fn a_failed_download_leaves_the_stored_list() {
    let kept = Fixture::downloaded();
    let line = "curl: (22) The requested URL returned error: 404";
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(failure(line))]);

    assert!(matches!(
        kept.store.download(&exec, &Languages::default()),
        Err(CatalogError::Request(RequestError::Failed(cause))) if cause == line
    ));
    assert_eq!(kept.names(&[]), ["B", "First"]);
}

#[test]
fn a_file_that_does_not_match_the_manifest_leaves_the_stored_list() {
    let kept = Fixture::downloaded();
    let (second, icons) = (list("Second"), icons_archive());
    let published = manifest(&second, &icons, "2");

    for (served, served_icons, refused) in [
        (list("Forged"), icons, source::LIST),
        (second, packed(b"forged"), source::ICONS),
    ] {
        let exec = serving(published.clone(), served, served_icons);

        assert!(matches!(
            kept.store.download(&exec, &Languages::default()),
            Err(CatalogError::Mismatch(name)) if name == refused
        ));
        assert_eq!(kept.names(&[]), ["B", "First"]);
    }

    assert!(!kept.store.has_newer(&upstream("First", "1")).unwrap());
}

#[test]
fn an_unknown_format_leaves_the_stored_list() {
    let kept = Fixture::downloaded();
    let exec = serving(r#"{"format": 2}"#.to_owned(), Vec::new(), Vec::new());

    assert!(matches!(
        kept.store.has_newer(&exec),
        Err(CatalogError::Format(2))
    ));
    assert!(matches!(
        kept.store.download(&exec, &Languages::default()),
        Err(CatalogError::Format(2))
    ));
    assert_eq!(kept.names(&[]), ["B", "First"]);
}

#[test]
fn a_list_stored_with_a_version_tag_is_shown_and_replaced() {
    let kept = Fixture::downloaded();
    let dir = kept.root.path().join("apps");
    fs::remove_file(dir.join(VERSION_FILE)).unwrap();
    fs::write(dir.join("tag"), "\"1\"").unwrap();

    let first = upstream("First", "1");
    assert_eq!(kept.names(&[]), ["B", "First"]);
    assert!(kept.store.has_newer(&first).unwrap());

    kept.store.download(&first, &Languages::default()).unwrap();
    assert!(!kept.store.has_newer(&first).unwrap());
    assert!(!dir.join("tag").exists());
}

#[test]
fn a_list_stored_without_theme_icons_is_shown_with_its_pictures() {
    let kept = Fixture::downloaded();
    let path = kept.root.path().join("apps").join(APPS_FILE);
    let stored = fs::read_to_string(&path).unwrap();
    assert!(stored.contains(r#""theme_icon":"a""#));

    let older = stored
        .replace(r#","theme_icon":"a""#, "")
        .replace(r#","theme_icon":null"#, "");

    assert!(!older.contains("theme_icon"));
    fs::write(&path, older).unwrap();

    // Without the published list there is nothing else to read the apps from.
    fs::remove_file(path.with_file_name(source::LIST)).unwrap();

    let apps = kept
        .store
        .load(&Languages::default())
        .unwrap()
        .unwrap()
        .apps;

    let first = apps.iter().find(|app| app.id == "a").unwrap();
    assert_eq!(
        (first.icon.as_deref(), &first.theme_icon),
        (Some("a.png"), &None)
    );
}
