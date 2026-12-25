use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::hub::Unanswered;
use crate::hub::fleet::Reload;
use crate::hub::test_support::{hub_with, local_target, reloading_hub};

const VIM: &str = "/nix/store/4c7jh9b6mws4v7m978iil3hg3w5jy2ab-vim-9.1";
const GIT: &str = "/nix/store/5c7jh9b6mws4v7m978iil3hg3w5jy2ab-git-2.50";
const GIT_DOC: &str = "/nix/store/6c7jh9b6mws4v7m978iil3hg3w5jy2ab-git-2.50-doc";

fn address(text: &str) -> CacheAddress {
    text.parse().unwrap()
}

#[test]
fn the_configured_caches_are_asked_before_the_known_ones() {
    let (asked, unasked) = addresses(&[
        "https://cache.nixos.org/?priority=10".to_owned(),
        "s3://mine?region=eu-west-1".to_owned(),
        "https://nix-community.cachix.org".to_owned(),
        "https://cache.nixos.org".to_owned(),
    ]);

    assert_eq!(asked[0], address("https://cache.nixos.org"));
    assert_eq!(asked[1], address("https://nix-community.cachix.org"));
    assert_eq!(asked.len(), KNOWN.len() + 1);
    assert_eq!(unasked, ["s3://mine"]);
}

#[test]
fn a_silent_cache_does_not_hide_the_others() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        let to = |text: &str| {
            call.args
                .iter()
                .any(|arg| arg.to_string_lossy().contains(text))
        };

        Ok(if to("cache.example.org") {
            success("0 404\n1 200\n")
        } else {
            failure("curl: (6) Could not resolve host")
        })
    });

    let caches = [
        address("https://gone.example.org"),
        address("https://cache.example.org"),
    ];

    let paths = [VIM.to_owned(), "/etc/passwd".to_owned(), GIT.to_owned()];
    let found = holders(&exec, &paths, &caches).unwrap();

    assert_eq!(found.silent, caches[..1]);
    assert_eq!(found.asked, caches[1..]);
    assert_eq!(
        found.found,
        BTreeMap::from([("git 2.50".to_owned(), vec![caches[1].clone()])])
    );
    assert_eq!((found.packages, found.left_out), (2, 0));

    let mut args = runner.calls().into_iter().flat_map(|call| call.args);
    assert!(args.all(|arg| !arg.to_string_lossy().contains("vim")));
}

#[test]
fn a_cache_that_answers_for_some_packages_is_named_as_incomplete() {
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success("0 200\n1 429\n")));
    let caches = [address("https://cache.example.org")];

    let found = holders(&exec, &[VIM.to_owned(), GIT.to_owned()], &caches).unwrap();

    assert_eq!(found.found.len(), 1);
    assert_eq!(
        (found.asked, found.silent),
        (caches.to_vec(), caches.to_vec())
    );
}

#[test]
fn a_long_list_is_cut_and_an_empty_one_asks_nobody() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("0 404\n")));
    let caches = [address("https://cache.example.org")];

    assert_eq!(holders(&exec, &[], &caches).unwrap(), Holders::default());
    assert!(runner.calls().is_empty());

    let found = holders(&exec, &vec![VIM.to_owned(); MAX_ASKED + 3], &caches).unwrap();
    assert_eq!((found.packages, found.left_out), (MAX_ASKED, 3));
}

#[test]
fn a_derivation_is_asked_for_by_its_main_output() {
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success(&format!("{GIT_DOC}\n{GIT}\n"))));

    let paths = paths_of(
        &exec,
        Wanted::Derivations(vec!["/nix/store/x.drv".to_owned()]),
    );

    assert_eq!(paths.unwrap(), [GIT]);
}

#[test]
fn the_places_of_a_cache_are_files_of_the_flake() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("caches.nix"),
        "{\n  nix.settings.substituters = [ \"https://cache.example.org\" ];\n}\n",
    )
    .unwrap();

    let (_runner, exec) = ScriptedRunner::start(|call| {
        let has = |text: &str| {
            call.args
                .iter()
                .any(|arg| arg.to_string_lossy().contains(text))
        };

        Ok(if has("config") && has("show") {
            success(include_str!(
                "../../../../../tests/fixtures/inputs/nix-config.json"
            ))
        } else if has("trusted-public-keys") {
            success(
                r#"{"enabled":true,"keys":[],"substituters":[{"value":"https://cache.example.org","files":["/nix/store/4c7jh9b6mws4v7m978iil3hg3w5jy2ab-source/caches.nix","/nix/store/5c7jh9b6mws4v7m978iil3hg3w5jy2ab-source/nixos/nix.nix"]}]}"#,
            )
        } else {
            failure("no")
        })
    });

    let hub = Hub::with_context(exec);
    let caches = read(&hub, &hub.nix(), &local_target(dir.path()));
    let [(cache, places)] = caches.host.as_ref().unwrap().substituters.as_slice() else {
        panic!("one cache is set");
    };

    assert_eq!(cache, "https://cache.example.org");
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].line, 2);
    assert_eq!(
        caches.addresses().collect::<Vec<_>>(),
        [
            "https://cache.example.org",
            "https://cache.nixos.org/",
            "https://nix-community.cachix.org"
        ]
    );
}

#[test]
fn a_list_that_cannot_be_read_gets_an_answer() {
    let read = |hub: &Arc<Hub>| {
        _ = load(hub);
        let mut messages = hub.mail.inputs.wait_take(Duration::from_secs(10));

        let Some(InputsMsg::Caches(CachesMsg::Read(reply))) = messages.pop() else {
            panic!("the list has an end");
        };

        reply.into_result().unwrap_err()
    };

    assert!(matches!(read(&hub_with(None)), Unanswered::NoTarget));

    let target = local_target("/flake".as_ref());
    let stopped = reloading_hub(target, Reload::SameFlake, |_| Ok(failure("error: no")));
    assert!(matches!(read(&stopped), Unanswered::Stopped));
}
