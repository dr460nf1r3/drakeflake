use drakeflake_caches::CacheError;
use drakeflake_flake::{Listed, LocalCaches};

use super::*;
use crate::hub::Unanswered;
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

fn caches() -> Caches {
    Caches {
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
    }
}

fn list() -> CacheList {
    let mut list = CacheList::default();

    let reply = list.reading.pretend((), Ok(caches()));
    list.handle(CachesMsg::Read(reply));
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

    let test = |shown: &CacheList| {
        let shown = shown.json();
        let rows = shown["rows"].as_array().unwrap();

        rows.iter().find(|row| row["address"] == NIXOS).unwrap()["test"].clone()
    };

    let first = list.tests.entry(address.clone()).or_default();
    let reply = first.request.pretend((), Ok(info(Some(40))));
    assert_eq!(test(&list)["running"], true);

    list.handle(CachesMsg::Tested(address.clone(), reply));
    assert_eq!(test(&list)["priority"], 40_i32);

    let second = list.tests.entry(address.clone()).or_default();
    let no_cache = Err(Unanswered::Failed(CacheError::NoCache));
    let refused = second.request.pretend((), no_cache);
    list.handle(CachesMsg::Tested(address, refused));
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
fn a_question_that_a_reload_ends_says_so() {
    let mut list = list();
    let reply = list.asking.pretend((), Err(Unanswered::Stopped));
    list.handle(CachesMsg::Held(reply));

    let shown = list.json();
    assert_eq!(shown["asking"], false);
    assert_ne!(shown["holders"]["error"], "");
}

/// Before the caches are read, then as their tests, the search and the question are answered.
pub fn every_form() -> impl Iterator<Item = Value> {
    let nixos = || NIXOS.parse::<CacheAddress>().unwrap();
    let mut shown = vec![CacheList::default().json()];

    let place = Location {
        file: "/flake/nix.nix".into(),
        line: 3,
        display: "nix.nix".to_owned(),
        local: true,
    };

    let mut list = list();

    if let Some(Ok(host)) = list.caches.as_mut().map(|caches| caches.host.as_mut()) {
        host.substituters[0].1.push(place);
    }

    shown.push(list.json());

    for result in [Ok(info(None)), Ok(info(Some(40))), Err(CacheError::NoCache)] {
        let test = list.tests.entry(nixos()).or_default();
        let reply = test.request.pretend((), result.map_err(Unanswered::Failed));
        list.handle(CachesMsg::Tested(nixos(), reply));
        shown.push(list.json());
    }

    let cachix = Cachix {
        address: nixos(),
        keys: vec![NIXOS_KEY.parse().unwrap()],
    };

    let reply = list.looking.pretend((), Ok(cachix));
    list.handle(CachesMsg::Cachix(reply));

    let holders = Holders {
        found: BTreeMap::from([("zfs-2.5.0".to_owned(), vec![nixos()])]),
        asked: vec![nixos()],
        silent: vec![nixos()],
        unasked: vec!["daemon".to_owned()],
        packages: 1,
        left_out: 0,
    };

    let held = list.asking.pretend((), Ok((None, holders)));
    list.handle(CachesMsg::Held(held));
    shown.push(list.json());
    shown.into_iter()
}

fn info(priority: Option<u32>) -> CacheInfo {
    CacheInfo {
        store_dir: "/nix/store".to_owned(),
        priority,
        seconds: 0.5,
    }
}

/// Else the page would wait for a list that never comes.
#[test]
fn a_list_without_a_target_says_why_and_can_be_read_again() {
    let mut list = CacheList::default();
    let reply = list.reading.pretend((), Err(Unanswered::NoTarget));
    list.handle(CachesMsg::Read(reply));

    let shown = list.json();
    assert_eq!(shown["loading"], false);
    assert_eq!(shown["loaded"], false);
    assert_ne!(shown["error"], "");
}

#[test]
fn holders_say_which_cache_is_configured() {
    let mut list = CacheList::default();
    let community = KNOWN[0];

    let holders = Holders {
        found: BTreeMap::from([(
            "git 2.50".to_owned(),
            vec![NIXOS.parse().unwrap(), community.address.parse().unwrap()],
        )]),
        packages: 1,
        ..Holders::default()
    };

    let answer = Ok((Some(caches()), holders));
    let reply = list.asking.pretend((), answer);
    list.handle(CachesMsg::Held(reply));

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
