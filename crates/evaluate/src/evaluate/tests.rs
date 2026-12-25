use std::fs;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

struct Values {
    _dir: tempfile::TempDir,
    cache: Cache,
    target: Target,
}

impl Values {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();

        Self {
            cache: Cache::at(dir.path().join("host")),
            target: Target {
                flake: "github:owner/flake".to_owned(),
                host: "box".into(),
                ..Target::default()
            },
            _dir: dir,
        }
    }

    fn evaluate(&self, exec: drakeflake_exec::Context) -> Result<String, FlakeError> {
        values_text(
            EvalContext {
                nix: &Nix::new(exec),
                target: &self.target,
                cache: &self.cache,
            },
            &OptionSource::System,
            &|_, _| {},
        )
        .0
    }
}

#[test]
fn a_file_that_cannot_be_written_leaves_the_run_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("file");
    fs::write(&blocked, "not a folder").unwrap();

    let evaluated = || Evaluated {
        result: "{}"
            .parse::<Fresh<ValueSnapshot>>()
            .map_err(EvaluateError::Parse),
        skipped: Vec::new(),
    };

    let into = |cache: Cache| move |values| cache.store_values(&OptionSource::System, &values);

    assert!(!save(
        "option values",
        evaluated(),
        into(Cache::at(blocked))
    ));
    assert!(save(
        "option values",
        evaluated(),
        into(Cache::at(dir.path().join("cache")))
    ));
}

#[test]
fn a_parse_error_keeps_its_cause() {
    use core::error::Error as _;

    let error = Evaluated::parsed(
        (Ok::<_, EvaluateError>("{".to_owned()), Vec::new()),
        OptionIndex::from_str,
    )
    .result
    .unwrap_err();

    assert!(
        error
            .source()
            .is_some_and(<dyn core::error::Error>::is::<serde_json::Error>)
    );
}

#[test]
fn both_failed_steps_are_shown_once() {
    let error = EvaluateError::Fallback {
        build: Box::new(FlakeError::Nix("build".to_owned())),
        eval: Box::new(FlakeError::Nix("eval".to_owned())),
    };

    assert_eq!(error.to_string(), "build\neval");
    assert!(
        core::error::Error::source(&error).is_none(),
        "the message already holds both steps"
    );
}

#[test]
fn an_old_skip_list_is_checked_and_replaced() {
    let values = Values::new();
    let old = old_skip_file(VALUES_SKIP_FILE);
    values.cache.write_list(&old, &["a.back", "a.bad"]).unwrap();

    let (_runner, exec) = ScriptedRunner::start(|call| {
        let apply = call.arg_after("--apply").unwrap_or_default();

        Ok(if apply.contains(r#"wanted = "a.bad""#) {
            failure("error: x\n… while evaluating attribute 'a.bad'")
        } else if apply.contains(r#"wanted = "a.back""#) {
            success(r#"{"a.back":{"_drakeflakeOption":"a.back","v":1}}"#)
        } else {
            success("{}")
        })
    });

    let text = values.evaluate(exec).unwrap();

    assert_eq!(text, r#"{"a.back":{"v":1}}"#);
    assert_eq!(values.cache.read_list(VALUES_SKIP_FILE), ["a.bad"]);
    assert!(!values.cache.contains(&old));
}

#[test]
fn an_old_skip_list_survives_a_failed_evaluation() {
    let values = Values::new();
    let old = old_skip_file(VALUES_SKIP_FILE);
    values.cache.write_list(&old, &["a.bad"]).unwrap();

    let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: boom")));
    values.evaluate(exec).unwrap_err();

    assert_eq!(values.cache.read_list(&old), ["a.bad"]);
    assert!(!values.cache.contains(VALUES_SKIP_FILE));
}

#[test]
fn a_home_is_never_asked_to_build_the_manual() {
    let values = Values::new();

    let (runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: broken")));
    let (text, _) = options_text(
        EvalContext {
            nix: &Nix::new(exec),
            target: &values.target,
            cache: &values.cache,
        },
        &OptionSource::Home,
        || panic!("there is nothing to fall back from"),
        &|_, _| {},
    );

    text.unwrap_err();
    let calls = runner.calls();
    assert!(!calls.is_empty() && calls.iter().all(|call| !call.has_arg("build")));
}

/// Seen on the entries of a Home Manager user, whose lists carry the user in their name.
#[test]
fn broken_options_are_skipped_by_the_next_evaluation_too() {
    let values = Values::new();
    let user = OptionSource::HomeManager("alice".into());
    let file = tree_file(&user, crate::cache::OPTIONS_SKIP_FILE);
    let run = |found: &str| {
        let counts = std::sync::Mutex::new(Vec::new());
        let ((), skipped) = evaluate_skipping(
            &values.cache,
            &file,
            |skips| {
                skips.list.push(found.to_owned());
                (skips.on_skip)(found, skips.list.len());
            },
            &|_, count| counts.lock().unwrap().push(count),
        );

        (skipped, counts.into_inner().unwrap())
    };

    let dropped = |name: &str| Skipped::Dropped(name.to_owned());

    assert_eq!(run("old"), (vec![dropped("old")], vec![1]));
    assert_eq!(run("new"), (vec![dropped("old"), dropped("new")], vec![2]));
}
