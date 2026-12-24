use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_store::DifferenceKind;
use tempfile::TempDir;

use super::*;
use crate::hub::test_support::local_target;

const OLD: &str = "4f2c1d0abc";

fn args(call: &Call) -> String {
    call.args
        .iter()
        .map(|arg| arg.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

fn entry(name: &str, value: &str) -> String {
    format!(
        r#""{name}":{{"_drakeflakeOption":"{name}","u":["/nix/store/x-source/a.nix"],"v":{value}}}"#
    )
}

/// The old commit sets another port, and git for alice. Bob does not evaluate there.
fn answer(call: &Call) -> drakeflake_exec::Captured {
    let line = args(call);
    let then = line.contains(&format!("rev={OLD}"));

    if call.has_arg("rev-parse") {
        return success(OLD);
    }

    if !line.contains("nixosConfigurations") {
        return failure("no fingerprint");
    }

    if line.contains("sys.config.home-manager.users or") {
        return success(r#"["alice","bob"]"#);
    }

    let values = if line.contains(r#"home-manager.users.${"alice"}"#) {
        entry("programs.git.enable", if then { "true" } else { "false" })
    } else if line.contains(r#"home-manager.users.${"bob"}"#) {
        if then {
            return failure("error: bob is broken");
        }

        entry("programs.vim.enable", "true")
    } else {
        let users = if then { "{}" } else { r#"{"alice":1}"# };

        format!(
            "{},{}",
            entry(
                "services.openssh.ports",
                if then { "[22]" } else { "[2222]" }
            ),
            entry("home-manager.users", users)
        )
    };

    success(&format!("{{{values}}}"))
}

fn folder() -> (TempDir, Target, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let target = local_target(dir.path());
    let cache = Cache::at(dir.path().join("cache"));
    (dir, target, cache)
}

fn names(comparison: &Comparison) -> Vec<&str> {
    comparison
        .found
        .iter()
        .map(|difference| difference.name.as_str())
        .collect()
}

#[test]
fn a_user_who_does_not_evaluate_on_one_side_is_left_out() {
    let (_dir, target, cache) = folder();
    let (_runner, exec) = ScriptedRunner::start(|call| Ok(answer(call)));

    let found = compare(
        &Nix::new(exec),
        &target,
        &cache,
        Side::Commit(OLD.to_owned()),
        Side::Now,
    )
    .unwrap();

    assert_eq!(
        names(&found),
        [
            "home-manager.users.alice.programs.git.enable",
            "services.openssh.ports"
        ]
    );
    assert_eq!(found.found[0].kind, DifferenceKind::Changed);
    assert_eq!(found.unread, BTreeSet::from([UserName::from("bob")]));
    assert_eq!(kept_commits(cache.dir().unwrap()), Vec::<String>::new());
}

#[test]
fn a_commit_is_evaluated_once() {
    let (_dir, target, cache) = folder();
    let (runner, exec) = ScriptedRunner::start(|call| {
        Ok(if call.has_arg("rev-parse") {
            success(OLD)
        } else if args(call).contains("sys.config.home-manager.users or") {
            success("null")
        } else {
            success(&format!("{{{}}}", entry("a", "1")))
        })
    });

    let nix = Nix::new(exec);
    let side = Side::Commit(OLD.to_owned());
    let first = settings(&nix, &target, &cache, &side).unwrap();
    let calls = runner.calls().len();
    let again = settings(&nix, &target, &cache, &side).unwrap();

    assert_eq!(first.values, again.values);
    assert_eq!(runner.calls().len(), calls);
}

#[test]
fn only_the_newest_commits_stay_cached() {
    let (_dir, _target, cache) = folder();

    for number in 0..COMMITS_CACHED + 2 {
        keep(
            &cache,
            &format!("{COMMIT_PREFIX}{number}.json"),
            &Settings::default(),
        );
        std::thread::sleep(core::time::Duration::from_millis(5));
    }

    cache.write(VALUES_FILE, "{}").unwrap();
    let kept = kept_commits(cache.dir().unwrap());

    assert_eq!(kept.len(), COMMITS_CACHED);
    assert_eq!(kept[0], format!("{COMMIT_PREFIX}7.json"));
    assert!(cache.contains(VALUES_FILE));
}

#[test]
fn an_option_that_fails_on_one_side_is_no_difference() {
    let (_dir, target, cache) = folder();
    let known = Settings {
        skipped: BTreeSet::from(["a".to_owned()]),
        ..Settings::default()
    };

    keep(
        &cache,
        &format!("{COMMIT_PREFIX}aa-v{EVAL_VERSION}.json"),
        &known,
    );

    let values = format!("{{{},{}}}", entry("a", "1"), entry("b", "1"));
    let other = Settings {
        values: serde_json::from_str(&values).unwrap(),
        ..Settings::default()
    };

    keep(
        &cache,
        &format!("{COMMIT_PREFIX}bb-v{EVAL_VERSION}.json"),
        &other,
    );

    let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("not needed")));
    let side = |hash: &str| Side::Commit(hash.to_owned());
    let found = compare(&Nix::new(exec), &target, &cache, side("aa"), side("bb")).unwrap();

    assert_eq!(names(&found), ["b"]);
    assert_eq!(found.skipped, 1);
}

/// The hash comes from QML and becomes a file name.
#[test]
fn a_side_is_now_or_a_hash() {
    assert_eq!(Side::parse("now"), Some(Side::Now));
    assert_eq!(Side::parse("4f2c"), Some(Side::Commit("4f2c".to_owned())));

    for text in ["", "main", "../4f2c", "--all"] {
        assert_eq!(Side::parse(text), None, "{text}");
    }
}
