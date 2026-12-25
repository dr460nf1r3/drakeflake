use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_flake::Nix;
use tempfile::TempDir;

use super::*;

const COMMIT: &str = "4f2c1d0abc";

fn folder() -> (TempDir, Target, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "box".into(),
        ..Target::default()
    };

    let cache = Cache::at(dir.path().join("cache"));
    (dir, target, cache)
}

fn asks(call: &Call, text: &str) -> bool {
    call.args
        .iter()
        .any(|arg| arg.to_string_lossy().contains(text))
}

fn settings_of(context: EvalContext<'_>, commit: &str) -> Settings {
    Settings::of_commit(context, commit, || {
        Ok::<_, SettingsError>(format!("github:owner/flake/{commit}"))
    })
    .unwrap()
}

#[test]
fn a_commit_is_evaluated_once_and_the_newest_stay_cached() {
    let (_dir, target, cache) = folder();
    let (runner, exec) = ScriptedRunner::start(|call| {
        Ok(success(if asks(call, "sys.config.home-manager.users or") {
            "null"
        } else {
            r#"{"a":{"_drakeflakeOption":"a","v":1}}"#
        }))
    });

    let nix = Nix::new(exec);
    let context = EvalContext {
        nix: &nix,
        target: &target,
        cache: &cache,
    };

    let read = |commit: &str| settings_of(context, commit);

    let first = read(COMMIT);
    let calls = runner.calls().len();
    assert_eq!(first.values, read(COMMIT).values);
    assert_eq!(runner.calls().len(), calls);
    assert_eq!(
        first.snapshot().unwrap().value(&"a".into()),
        Some(&1_i32.into())
    );

    for number in 0..COMMITS_CACHED {
        std::thread::sleep(core::time::Duration::from_millis(5));
        read(&number.to_string());
    }

    let kept = cache.newest(COMMIT_PREFIX);
    assert_eq!(kept.len(), COMMITS_CACHED);
    assert!(kept[0].starts_with("commit-5-"), "{kept:?}");

    let before = runner.calls().len();
    read(COMMIT);
    assert!(runner.calls().len() > before, "the oldest one is gone");
}

#[test]
fn a_user_who_does_not_evaluate_is_named_and_the_commit_is_not_kept() {
    let (_dir, target, cache) = folder();
    let (_runner, exec) = ScriptedRunner::start(|call| {
        Ok(if asks(call, "sys.config.home-manager.users or") {
            success(r#"["bob"]"#)
        } else if asks(call, r#"home-manager.users.${"bob"}"#) {
            failure("error: bob is broken")
        } else {
            success(r#"{"home-manager.users":{"_drakeflakeOption":"home-manager.users","v":1}}"#)
        })
    });

    let context = EvalContext {
        nix: &Nix::new(exec),
        target: &target,
        cache: &cache,
    };

    let found = settings_of(context, COMMIT);

    assert_eq!(found.unread, [UserName::from("bob")].into());
    assert_eq!(found.values, Map::new(), "the users repeat their settings");
    assert_eq!(cache.newest(COMMIT_PREFIX), Vec::<String>::new());
}
