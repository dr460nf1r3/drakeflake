use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

/// Asks for a rebuild of a flake whose `flake.nix` lists the file in `modules`, where the scan does not look.
fn asked(answer: Captured) -> (bool, Vec<String>, Arc<Hub>) {
    let flake = tempfile::tempdir().unwrap();
    fs::write(
        flake.path().join("flake.nix"),
        "{ outputs = _: { modules = [ ./drakeflake.nix ]; }; }",
    )
    .unwrap();

    let (_runner, context) = ScriptedRunner::start(move |call| {
        Ok(if call.program == "nix" {
            answer.clone()
        } else {
            success("")
        })
    });

    let hub = Arc::new(Hub::with_context(context));
    hub.session()
        .update(|state| state.target = Some(local_target(flake.path())));

    let target = hub.target().unwrap();
    let ready = Exclusive::detached(&hub)
        .prepare_plan(&target, &hello_state(), Mode::Switch)
        .is_some();

    (ready, console_lines(&hub), hub)
}

#[test]
fn a_file_only_nix_finds_is_imported() {
    let (ready, lines, hub) = asked(success("[\"/nix/store/x-source/drakeflake.nix\"]"));

    assert!(ready, "{lines:?}");
    assert_eq!(
        hub.session().snapshot().evaluated_import,
        hub.managed_file().ok(),
        "the warning on the Changes page goes too"
    );
}

#[test]
fn a_rebuild_is_refused_without_a_yes_from_nix() {
    for (answer, reason) in [
        (
            success("[\"/nix/store/x-source/configuration.nix\"]"),
            "the flake does not import",
        ),
        (failure("error: syntax error"), "Nix cannot tell"),
    ] {
        let (ready, lines, hub) = asked(answer);

        assert!(!ready, "{reason}");
        assert!(
            lines.iter().any(|line| line.contains(reason)),
            "{reason}: {lines:?}"
        );
        assert_eq!(hub.session().snapshot().evaluated_import, None);
    }
}
