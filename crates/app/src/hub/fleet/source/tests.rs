use drakeflake_config::ProgramSource;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure};

use super::super::read_again;
use super::*;
use crate::hub::Hub;
use crate::hub::fleet::FleetProblem;
use crate::hub::test_support::{console_lines, local_target};

#[test]
fn reading_the_hive_again_builds_the_input_again() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, context) = ScriptedRunner::start(|call: &Call| {
        Ok(failure(if call.has_arg("build") {
            "error: attribute 'colmena' missing"
        } else {
            "error: flake does not provide attribute 'colmenaHive'"
        }))
    });

    let hub = Hub::with_context(context);
    let nix = hub.nix();
    let settings = Fleet {
        colmena_source: ProgramSource::FlakeInput,
        ..Fleet::default()
    };

    let programs = programs(&nix, hub.console(), &settings).with_env(|_| None);
    let build_again = || {
        assert!(matches!(
            programs.colmena(dir.path()),
            Err(FleetProblem::Missing)
        ));

        let calls = runner.calls();
        calls.iter().filter(|call| call.has_arg("build")).count()
    };

    assert_eq!(build_again(), 1);
    assert_eq!(build_again(), 1);
    assert_eq!(
        console_lines(&hub),
        [
            format!(
                "Building the colmena input of {} with nix build. This can take some minutes.",
                dir.path().display()
            ),
            "The flake has no colmena input. Using colmena from PATH.".to_owned(),
        ]
    );

    let target = local_target(dir.path());
    read_again(&hub, &nix, &target, hub.session().generation());

    assert_eq!(build_again(), 2);
}
