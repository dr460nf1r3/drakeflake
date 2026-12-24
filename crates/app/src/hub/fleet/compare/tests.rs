use std::path::PathBuf;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_exec::{Captured, ExecError, LineSink};
use drakeflake_fleet::{Colmena, Effect};

use super::super::tests::temp_cache;
use super::*;

const ALPHA: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const SYSTEMS: &str =
    r#"{"alpha":"/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha","delta":null}"#;
const DELTA_ERROR: &str = "error: delta has no system yet";
const UNLOADABLE: &str = "ERROR Failed to load the hive: Child process exited with error code: 102";

/// colmena 0.6.0. `eval` answers the run over all nodes with `systems` and a run of one node with `node`.
fn scripted(
    systems: fn() -> Result<Captured, ExecError>,
    node: fn() -> Captured,
) -> (Arc<ScriptedRunner>, Nix) {
    let (runner, context) = ScriptedRunner::start(move |call: &Call| {
        if call.has_arg("--version") {
            return Ok(success("Colmena 0.6.0\n"));
        }

        if call.arg_after("-E").unwrap_or_default().contains("tryEval") {
            systems()
        } else {
            Ok(node())
        }
    });

    (runner, Nix::new(context))
}

fn run(nix: &Nix, cache: &Cache, colmena: Option<Colmena>) -> Compared {
    let locate = move |_: &Path| Ok(colmena.clone());
    let comparison = Comparison {
        nix,
        dir: Path::new("/flake"),
        locate: &locate,
        cache,
        fingerprint: Some("abc"),
        output: &LineSink::new(|_| {}),
    };

    let compared = compare(&comparison, &["alpha".to_owned(), "delta".to_owned()]);
    store(&comparison, &compared, &BTreeMap::new());
    compared
}

fn stub(name: &str) -> Colmena {
    Colmena::new(PathBuf::from(format!("/stub/compare-{name}/colmena")))
}

#[test]
fn a_comparison_keeps_each_node_and_stores_the_result() {
    let (runner, nix) = scripted(|| Ok(success(SYSTEMS)), || failure(DELTA_ERROR));
    let (_dir, cache) = temp_cache();

    let Compared::Done(systems) = run(&nix, &cache, Some(stub("done"))) else {
        panic!("the comparison did not finish");
    };

    assert_eq!(systems["alpha"], Expected::from_path(ALPHA));
    assert_eq!(
        systems["delta"],
        Expected::Broken(Some("delta has no system yet".to_owned()))
    );
    assert_eq!(
        drakeflake_evaluate::cached_systems(&cache, "abc"),
        Some(systems)
    );
    assert!(
        runner
            .calls()
            .iter()
            .filter(|call| call.has_arg("eval"))
            .all(|call| call.cwd.as_deref() == Some(Path::new("/flake")))
    );
}

#[test]
fn a_cancelled_comparison_stores_nothing() {
    let (_, nix) = scripted(|| Err(ExecError::Cancelled(None)), || success(""));
    let (_dir, cache) = temp_cache();

    assert!(matches!(
        run(&nix, &cache, Some(stub("cancelled"))),
        Compared::Cancelled
    ));
    assert_eq!(drakeflake_evaluate::cached_systems(&cache, "abc"), None);
}

#[test]
fn a_missing_colmena_fails_the_comparison() {
    let (runner, nix) = scripted(|| Ok(success(SYSTEMS)), || success(""));
    let (_dir, cache) = temp_cache();

    assert!(matches!(
        run(&nix, &cache, None),
        Compared::Failed(FleetProblem::Missing)
    ));
    assert!(runner.calls().is_empty());
}

#[test]
fn a_hive_that_does_not_load_fails_without_a_run_per_node() {
    let (runner, nix) = scripted(|| Ok(failure(UNLOADABLE)), || success(""));
    let (_dir, cache) = temp_cache();

    let compared = run(&nix, &cache, Some(stub("unloadable")));

    assert!(
        matches!(compared, Compared::Failed(FleetProblem::Colmena(_))),
        "{compared:?}"
    );
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_stored_comparison_comes_back_from_the_cache_only() {
    let (_dir, cache) = temp_cache();
    let systems = Systems::from([("alpha".to_owned(), Expected::from_path(ALPHA))]);

    let verdicts = BTreeMap::from([(
        "alpha".to_owned(),
        Verdict {
            commit: "4f2c1d0".to_owned(),
            effect: Effect::Same,
        },
    )]);

    assert!(cached(&cache, Some("abc")).is_none());

    drakeflake_evaluate::store_systems(&cache, "abc", &systems);
    drakeflake_evaluate::store_verdicts(&cache, "abc", &verdicts);

    let Some(FleetMsg::Systems(FleetSystems {
        compared: Compared::Done(found),
        verdicts: found_verdicts,
        origin: Origin::Cache,
    })) = cached(&cache, Some("abc"))
    else {
        panic!("no stored systems");
    };

    assert_eq!(found, systems);
    assert_eq!(found_verdicts, verdicts);
    assert!(cached(&cache, Some("def")).is_none());
    assert!(cached(&cache, None).is_none());
}
