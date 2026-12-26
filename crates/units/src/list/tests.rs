use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const UNITS: &str = r#"[
    {"unit":"dev-disk-by\\x2dlabel-x.device","load":"loaded","active":"active","sub":"plugged","description":"/dev/x"},
    {"unit":"backup.service","load":"loaded","active":"failed","sub":"failed","description":"<b>Backup</b>"},
    {"unit":"web.service","load":"loaded","active":"activating","sub":"auto-restart","description":"Web"},
    {"unit":"--now","load":"loaded","active":"active","sub":"running","description":"no unit"}
]"#;

#[test]
fn units_keep_their_text_and_a_bad_name_is_left_out() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(UNITS))]);
    let found = list(&exec, Manager::User, Which::All).unwrap();
    let names: Vec<&str> = found.iter().map(|unit| unit.name.as_str()).collect();

    assert_eq!(
        names,
        [
            r"dev-disk-by\x2dlabel-x.device",
            "backup.service",
            "web.service"
        ]
    );
    assert_eq!(found[1].description, "<b>Backup</b>");
    assert_eq!(
        found.iter().map(Unit::is_failing).collect::<Vec<_>>(),
        [false, true, true]
    );
    assert_eq!(runner.calls()[0].args[0], "--user");
}

#[test]
fn the_reason_of_a_refused_question_is_kept() {
    let (_, exec) = ScriptedRunner::answering(vec![
        Ok(failure("Failed to connect to bus: No medium found\n\n")),
        Ok(success("no json")),
    ]);

    let failed = list(&exec, Manager::System, Which::Failed).unwrap_err();
    assert_eq!(
        failed.to_string(),
        "Failed to connect to bus: No medium found"
    );
    assert!(matches!(
        installed(&exec, Manager::System),
        Err(UnitsError::Unreadable(_))
    ));
}

#[test]
fn a_template_is_no_unit_that_could_run() {
    let files = r#"[{"unit_file":"getty@.service","state":"enabled","preset":null},
                    {"unit_file":"cups.service","state":"static","preset":null}]"#;

    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(files))]);

    assert_eq!(
        installed(&exec, Manager::System).unwrap(),
        ["cups.service".parse().unwrap()]
    );
}
