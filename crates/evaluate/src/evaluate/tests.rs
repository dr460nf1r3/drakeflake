use super::*;

#[test]
fn a_file_that_cannot_be_written_leaves_the_run_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("file");
    fs::write(&blocked, "not a folder").unwrap();

    let evaluated = || Evaluated {
        result: Ok(("{}".to_owned(), ())),
        skipped: Vec::new(),
    };

    let into = |cache: Cache| move |text: &str| cache.write(VALUES_FILE, text).is_ok();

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

    let error = parse_json(
        Ok::<_, EvaluateError>("{".to_owned()),
        OptionIndex::from_str,
    )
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
