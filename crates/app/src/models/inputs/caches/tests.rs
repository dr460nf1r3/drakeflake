use drakeflake_flake::{Listed, LocalCaches};

use super::*;
use crate::hub::caches::OfHost;

const NIXOS: &str = "https://cache.nixos.org";
const NIXOS_KEY: &str = "cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY=";

fn listed(values: &[&str]) -> Listed {
    Listed {
        value: values.iter().map(|value| (*value).to_owned()).collect(),
    }
}

fn unplaced(values: &[&str]) -> Vec<(String, Vec<Location>)> {
    values
        .iter()
        .map(|value| ((*value).to_owned(), Vec::new()))
        .collect()
}

fn list() -> CacheList {
    let mut list = CacheList::default();

    list.handle(CachesMsg::Read(Caches {
        host: Ok(OfHost {
            enabled: true,
            substituters: unplaced(&["https://cache.nixos.org/", "https://alpha.example.org"]),
            keys: unplaced(&[NIXOS_KEY]),
        }),
        local: Ok(LocalCaches {
            substituters: listed(&[NIXOS, "daemon"]),
            keys: listed(&[NIXOS_KEY]),
        }),
        is_here: true,
    }));

    list
}

#[test]
fn a_cache_is_one_row_with_or_without_a_slash() {
    let shown = list().json();
    let rows = shown["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);

    let row = |address: &str| {
        rows.iter()
            .find(|row| row["address"] == address)
            .unwrap()
            .clone()
    };

    let nixos = row(NIXOS);
    assert_eq!(
        (&nixos["host"], &nixos["here"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(nixos["host_lacks_key"], false);

    let alpha = row("https://alpha.example.org");
    assert_eq!(
        (&alpha["host"], &alpha["here"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(alpha["host_lacks_key"], true);
    assert_eq!(alpha["here_lacks_key"], false);

    assert_eq!(row("daemon")["testable"], false);
    assert_eq!(
        shown["keys"],
        json!([{ "key": NIXOS_KEY, "host": true, "here": true }])
    );
}

#[test]
fn a_test_shows_that_it_runs_and_what_it_found() {
    let mut list = list();
    let address: CacheAddress = NIXOS.parse().unwrap();
    list.tests.insert(address.clone(), None);

    let test = |shown: &CacheList| {
        let shown = shown.json();
        let rows = shown["rows"].as_array().unwrap();

        rows.iter().find(|row| row["address"] == NIXOS).unwrap()["test"].clone()
    };

    assert_eq!(test(&list)["running"], true);

    list.handle(CachesMsg::Tested(
        address.clone(),
        Ok(CacheInfo {
            store_dir: "/nix/store".to_owned(),
            priority: Some(40),
            seconds: 0.5,
        }),
    ));
    assert_eq!(test(&list)["priority"], 40_i32);

    list.handle(CachesMsg::Tested(address, Err(CacheError::NoCache)));
    assert_eq!(test(&list)["running"], false);
    assert_ne!(test(&list)["error"], "");
}

#[test]
fn a_bad_cachix_name_is_refused_and_an_empty_one_forgets_the_answer() {
    let hub = Arc::new(Hub::default());
    let mut list = CacheList::default();

    list.look_up(&hub, "../admin");
    let shown = list.json();
    assert_ne!(shown["cachix_error"], "");
    assert_eq!(shown["looking"], false);

    list.look_up(&hub, "");
    assert_eq!(list.json()["cachix_error"], "");
}

#[test]
fn a_question_that_a_reload_ends_can_be_asked_again() {
    let token = CancelToken::default();
    let mut list = CacheList {
        asking: Some(token.clone()),
        ..CacheList::default()
    };

    list.handle(CachesMsg::Stopped);
    assert_eq!(list.json()["asking"], true, "an older question ended");

    token.cancel();
    list.handle(CachesMsg::Stopped);
    assert_eq!(list.json()["asking"], false);
}

#[test]
fn holders_say_which_cache_is_configured() {
    let mut list = list();
    let community = KNOWN[0];

    list.handle(CachesMsg::Held(Ok(Holders {
        found: BTreeMap::from([(
            "git 2.50".to_owned(),
            vec![NIXOS.parse().unwrap(), community.address.parse().unwrap()],
        )]),
        packages: 1,
        ..Holders::default()
    })));

    let shown = list.json();
    assert_eq!(shown["asking"], false);
    assert_eq!(
        shown["holders"]["found"]["git 2.50"],
        json!([
            { "address": NIXOS, "name": "cache.nixos.org", "configured": true, "key": "" },
            { "address": community.address, "name": community.name, "configured": false, "key": community.key },
        ])
    );
}
