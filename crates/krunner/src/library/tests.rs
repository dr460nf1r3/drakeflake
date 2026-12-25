use core::time::Duration;
use std::time::Instant;

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::query::find;

const NOTHING: [&str; 0] = [];

fn library(dir: &std::path::Path) -> Arc<Library> {
    library_of(dir, SystemKind::NixOs)
}

fn library_of(dir: &std::path::Path, kind: SystemKind) -> Arc<Library> {
    let dir = dir.to_owned();

    Arc::new(Library::new(Box::new(move || {
        Some(Active {
            cache: Cache::at(dir.clone()),
            kind,
        })
    })))
}

fn ids(library: &Arc<Library>, text: &str) -> Vec<String> {
    let Some((index, pages)) = library.open() else {
        return Vec::new();
    };

    find(&index, pages, text)
        .iter()
        .map(|found| found.hit.to_string())
        .collect()
}

fn package(cache: &Cache, attr: &str) {
    let text = format!(r#"{{"{attr}":{{"v":"1","d":"Text"}}}}"#);
    cache.write(PACKAGES_FILE, &text).unwrap();
}

#[test]
fn nothing_is_found_before_the_first_evaluation() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path());

    assert_eq!(ids(&library, "nix inputs"), NOTHING);
    assert!(!Cache::at(dir.path().to_owned()).contains(SEARCH_FILE));
}

#[test]
fn options_carry_their_value_and_home_options_their_user() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_owned());
    let [home_options, home_values] = home_files("alice");

    for (file, text) in [
        (
            OPTIONS_FILE,
            r#"{"services.openssh.enable":{"description":"Whether to enable `sshd`.\n\nMore.","type":"boolean"},
                "services.openssh.broken":{"description":"Fails","type":"boolean"}}"#,
        ),
        (
            VALUES_FILE,
            r#"{"services.openssh.enable":{"v":true},
                "services.openssh.broken":{"v":{"_drakeflakeError":true}}}"#,
        ),
        (HOME_USERS_FILE, r#"["alice"]"#),
        (
            &home_options,
            r#"{"home-manager.users.alice.programs.openssh.package":{"description":"","type":"package"}}"#,
        ),
        (&home_values, "{}"),
    ] {
        cache.write(file, text).unwrap();
    }

    let (index, pages) = library(dir.path()).open().unwrap();
    let found = find(&index, pages, "nixopt openssh");
    let below = |id: &str| {
        found
            .iter()
            .find(|one| one.hit.to_string() == id)
            .unwrap()
            .subtext
            .clone()
    };

    assert_eq!(
        below("option:services.openssh.enable"),
        "true · Whether to enable sshd."
    );
    assert_eq!(below("option:services.openssh.broken"), "Fails");
    assert_eq!(
        below("home:alice:home-manager.users.alice.programs.openssh.package"),
        "Home Manager of alice"
    );
}

#[test]
fn the_older_index_answers_until_the_new_one_is_ready() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_owned());
    package(&cache, "firefox");
    let first = library(dir.path());
    assert_eq!(ids(&first, "nix firefox"), ["package:firefox"]);

    package(&cache, "thunderbird");

    for library in [&first, &library(dir.path())] {
        assert_eq!(
            ids(library, "nix firefox"),
            ["package:firefox"],
            "an evaluation is running"
        );
    }

    cache.write(FINGERPRINT_FILE, "done").unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);

    while ids(&first, "nix thunderbird").is_empty() {
        assert!(Instant::now() < deadline, "the index is never made again");
        std::thread::sleep(Duration::from_millis(10));
    }

    assert_eq!(ids(&first, "nix firefox"), NOTHING);
}

#[test]
fn the_fleet_page_needs_a_hive() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_owned());
    package(&cache, "firefox");
    let library = library(dir.path());

    assert_eq!(ids(&library, "nix fleet"), NOTHING);
    cache.write(FLEET_FILE, "{}").unwrap();
    assert_eq!(ids(&library, "nix fleet"), ["page:fleet"]);
}

#[test]
fn a_home_on_its_own_has_no_pages_of_a_system() {
    let dir = tempfile::tempdir().unwrap();
    package(&Cache::at(dir.path().to_owned()), "firefox");
    let pages = |kind| {
        let (_, pages) = library_of(dir.path(), kind).open().unwrap();
        pages.collect::<Vec<_>>()
    };

    assert!(pages(SystemKind::NixOs).contains(&Section::Caches));
    let home = pages(SystemKind::Home);
    assert!(home.contains(&Section::Options));
    assert!(!home.iter().any(|page| SYSTEM_PAGES.contains(page)));
}

#[test]
fn the_machine_is_asked_for_its_name_once_per_host_list() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("alpha.example.org\n")));
    let chosen = Chosen::default();
    let homes = |names: &[&str]| {
        names
            .iter()
            .map(|name| Host {
                name: (*name).into(),
                kind: SystemKind::Home,
            })
            .collect::<Vec<_>>()
    };

    for _ in 0_u8..3 {
        let host = chosen.host(&exec, homes(&["bob"]), None, None).unwrap();
        assert_eq!(host.name, "bob");
    }

    assert_eq!(runner.calls().len(), 1);

    let both = homes(&["bob", "carol"]);
    let host = chosen
        .host(&exec, both.clone(), Some("carol"), None)
        .unwrap();

    assert_eq!(host.name, "carol");
    chosen.host(&exec, both, None, None);
    assert_eq!(runner.calls().len(), 2);
}
