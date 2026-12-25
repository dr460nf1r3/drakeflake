use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const CACHIX: &str = include_str!("../../../../tests/fixtures/inputs/cachix.json");

fn community() -> CacheAddress {
    "https://nix-community.cachix.org".parse().unwrap()
}

#[test]
fn cachix_names_the_address_and_the_key() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success(&format!("{CACHIX}\n200 0.1"))));

    let found = cachix(&exec, &"nix-community".parse().unwrap()).unwrap();

    assert_eq!(found.address, community());
    assert_eq!(
        found.keys[0].as_str(),
        "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs="
    );
    assert!(runner.calls()[0].has_arg("https://cachix.org/api/v1/cache/nix-community"));
}

#[test]
fn an_answer_with_a_bad_address_or_key_is_refused() {
    let name: CachixName = "x".parse().unwrap();
    let ask = |answer: String| {
        let (_runner, exec) = ScriptedRunner::start(move |_| Ok(success(&answer)));
        cachix(&exec, &name).unwrap_err()
    };

    assert!(matches!(
        ask(format!("{}\n200 0.1", CACHIX.replace("https:", "http:"))),
        CacheError::Address
    ));
    assert!(matches!(
        ask(format!("{}\n200 0.1", CACHIX.replace("3Fs=", ""))),
        CacheError::Key
    ));
    assert!(matches!(
        ask("no\n401 0.1".to_owned()),
        CacheError::NotFound
    ));
}

#[test]
fn a_name_cannot_change_the_address() {
    for text in ["", "../x", "a/b", "A", "a?b", &"a".repeat(51)] {
        assert!(text.parse::<CachixName>().is_err(), "{text}");
    }
}

#[test]
fn a_cache_tells_its_store_and_priority() {
    let ask = |answer: &'static str| {
        let (_runner, exec) = ScriptedRunner::start(move |_| Ok(success(answer)));
        info(&exec, &community())
    };

    let found =
        ask("StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 41\n\n200 0.074066").unwrap();

    assert_eq!(found.store_dir, "/nix/store");
    assert_eq!(found.priority, Some(41));
    assert!(found.seconds > 0.07_f64);

    assert!(matches!(
        ask("<html></html>\n200 0.1"),
        Err(CacheError::NoCache)
    ));
    assert!(matches!(ask("\n503 0.1"), Err(CacheError::Status(code)) if code == "503"));
}

#[test]
fn only_hashes_reach_a_cache() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("1 200\n0 404\n")));
    let hashes = [
        "00000000000000000000000000000000",
        "1111111111111111111111111111111a",
    ];

    assert_eq!(
        holds(&exec, &community(), &hashes).unwrap(),
        [Some(false), Some(true)]
    );

    let calls = runner.calls();
    assert_eq!(calls[0].args[0], "-q");
    assert!(calls[0].has_arg("-I"));
    assert!(
        calls[0]
            .has_arg("https://nix-community.cachix.org/00000000000000000000000000000000.narinfo")
    );
}

#[test]
fn a_cache_without_an_answer_is_not_one_without_the_package() {
    let (_runner, exec) =
        ScriptedRunner::start(|_| Ok(failure("curl: (6) Could not resolve host")));

    let error = holds(&exec, &community(), &["00000000000000000000000000000000"]).unwrap_err();
    assert!(error.to_string().contains("Could not resolve host"));
}

#[test]
fn a_busy_cache_says_nothing_about_the_package() {
    let ask = |answer: &'static str| {
        let (_runner, exec) = ScriptedRunner::start(move |_| Ok(success(answer)));
        holds(&exec, &community(), &["0", "1", "2"])
    };

    assert_eq!(
        ask("0 200\n1 429\n2 403\n").unwrap(),
        [Some(true), None, Some(false)]
    );
    assert!(matches!(
        ask("0 000\n1 503\n2 503\n"),
        Err(CacheError::Status(code)) if code == "503"
    ));
}
