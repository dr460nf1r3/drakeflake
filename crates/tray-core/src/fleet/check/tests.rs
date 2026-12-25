use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_flake::SystemKind;
use drakeflake_fleet::{COLMENA_ENV, Expected, Verdict};

use super::*;

const NODES: &str = r#"{"alpha":{"targetHost":"192.0.2.10"},"beta":{"targetHost":"192.0.2.11"},"gamma":{},"delta":{"broken":{}}}"#;
const OTHER_NODES: &str = r#"{"alpha":{"targetHost":"192.0.2.20"}}"#;
const RUNNING: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const FLAKE: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const BROKEN: &str = "error:\n       … while calling the 'throw' builtin\n\n       error: alpha has no system yet\nERROR -----";

struct Hive {
    _root: tempfile::TempDir,
    root: PathBuf,
}

impl Hive {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().to_path_buf();

        Self {
            _root: root,
            root: path,
        }
    }

    /// As the app does when it reads the hive of `folder`.
    fn read_by_the_app(&self, folder: &str, host: &str) -> Target {
        let target = Target {
            flake: folder.to_owned(),
            host: host.into(),
            kind: SystemKind::NixOs,
        };

        drakeflake_evaluate::remember_fleet_target(Some(&self.root), folder, &target);
        target
    }

    fn check(&self, nix: &Nix, folder: &str) -> Result<Checked, FleetProblem> {
        let settings = drakeflake_config::Fleet::default();

        // Versions are kept per program, and each test has its own.
        let colmena = self.root.join("stub/colmena");
        let programs = Programs::new(nix, &settings)
            .with_env(|name| (name == COLMENA_ENV).then(|| colmena.clone().into()));

        let sources = Sources {
            cache_root: Some(&self.root),
            settings: &settings,
            ssh_config: &|| None,
            programs: &programs,
            fingerprint: &|_, target| Some(format!("fingerprint of {}", target.flake)),
        };

        check_flake(nix, folder, &sources)
    }
}

/// alpha answers with its system, beta cannot be reached.
fn status_run() -> Captured {
    let stderr = format!(
        " INFO Using flake: path:/flake\nalpha | @@drakeflake current\nalpha | {RUNNING}\nalpha | @@drakeflake state\nalpha | running\nalpha | @@drakeflake version\nalpha | {{\"configurationRevision\":\"4f2c1d0\"}}\nalpha | @@drakeflake end\nalpha | Succeeded\n beta | Failed: Child process exited with error code: 255\n"
    );

    Captured::new(Some(1), Vec::new(), stderr)
}

fn scripted(nodes: Result<&'static str, &'static str>) -> (Arc<ScriptedRunner>, Nix) {
    let (runner, context) = ScriptedRunner::start(move |call: &Call| {
        if call.has_arg("--version") {
            return Ok(success("Colmena 0.6.0\n"));
        }

        if call.has_arg("eval") {
            let other = call
                .cwd
                .as_deref()
                .is_some_and(|dir| dir.ends_with("other"));

            return Ok(match nodes {
                Ok(_) if other => success(OTHER_NODES),
                Ok(json) => success(json),
                Err(stderr) => failure(stderr),
            });
        }

        Ok(status_run())
    });

    (runner, Nix::new(context))
}

fn lines(checked: &Checked) -> Vec<String> {
    checked.alerts.lines().collect()
}

#[test]
fn a_check_names_offline_and_broken_nodes() {
    let hive = Hive::new();
    let (runner, nix) = scripted(Ok(NODES));
    hive.read_by_the_app("/srv/infra", "alpha");

    let checked = hive.check(&nix, "/srv/infra").unwrap();

    assert_eq!(checked.nodes, 4);
    assert_eq!(
        lines(&checked),
        ["beta: offline", "delta: does not evaluate"]
    );

    let exec = runner
        .calls()
        .into_iter()
        .find(|call| call.has_arg("exec"))
        .unwrap();

    assert_eq!(
        exec.arg_after("--on"),
        Some("alpha,beta"),
        "gamma has no host"
    );
    assert_eq!(exec.cwd.as_deref(), Some(Path::new("/srv/infra")));
}

#[test]
fn a_name_colmena_cannot_select_is_no_finding() {
    let hive = Hive::new();
    let (runner, nix) = scripted(Ok(r#"{"web,db":{"targetHost":"192.0.2.12"}}"#));
    hive.read_by_the_app("/srv/infra", "alpha");

    let checked = hive.check(&nix, "/srv/infra").unwrap();

    assert_eq!(checked.nodes, 1);
    assert!(checked.alerts.is_empty());
    assert!(!runner.calls().iter().any(|call| call.has_arg("exec")));
}

#[test]
fn a_stored_comparison_marks_a_node_out_of_sync() {
    let hive = Hive::new();
    let (_runner, nix) = scripted(Ok(NODES));
    let target = hive.read_by_the_app("/srv/infra", "alpha");

    drakeflake_evaluate::store_systems(
        &Cache::for_target_in(Some(&hive.root), &target),
        "fingerprint of /srv/infra",
        &BTreeMap::from([("alpha".to_owned(), Expected::from_path(FLAKE))]),
    );

    let checked = hive.check(&nix, "/srv/infra").unwrap();

    assert_eq!(lines(&checked)[0], "alpha: out of sync with the flake");
}

#[test]
fn a_node_that_newer_commits_do_not_change_is_no_finding() {
    let hive = Hive::new();
    let (_runner, nix) = scripted(Ok(NODES));
    let target = hive.read_by_the_app("/srv/infra", "alpha");
    let cache = Cache::for_target_in(Some(&hive.root), &target);

    let store = |commit: &str| {
        let verdict = Verdict {
            commit: commit.to_owned(),
            effect: Effect::Same,
        };

        drakeflake_evaluate::store_systems(
            &cache,
            "fingerprint of /srv/infra",
            &BTreeMap::from([("alpha".to_owned(), Expected::from_path(FLAKE))]),
        );
        drakeflake_evaluate::store_verdicts(
            &cache,
            "fingerprint of /srv/infra",
            &BTreeMap::from([("alpha".to_owned(), verdict)]),
        );
    };

    store("4f2c1d0");
    assert_eq!(
        lines(&hive.check(&nix, "/srv/infra").unwrap()),
        ["beta: offline", "delta: does not evaluate"]
    );

    store("aaaaaaa");
    assert_eq!(
        lines(&hive.check(&nix, "/srv/infra").unwrap())[0],
        "alpha: out of sync with the flake",
        "the verdict is about another commit"
    );
}

#[test]
fn two_flakes_with_a_node_of_the_same_name_stay_apart() {
    let hive = Hive::new();
    let (runner, nix) = scripted(Ok(NODES));
    hive.read_by_the_app("/srv/infra", "alpha");
    hive.read_by_the_app("/srv/other", "alpha");

    let infra = hive.check(&nix, "/srv/infra").unwrap();
    let other = hive.check(&nix, "/srv/other").unwrap();

    assert_eq!(infra.nodes, 4);
    assert_eq!(other.nodes, 1);
    assert!(other.alerts.is_empty(), "{:?}", lines(&other));

    let evaluations = || {
        runner
            .calls()
            .iter()
            .filter(|call| call.has_arg("eval"))
            .count()
    };

    let before = evaluations();

    let again = hive.check(&nix, "/srv/infra").unwrap();

    assert_eq!(again, infra);
    assert_eq!(
        evaluations(),
        before,
        "each node list is cached for its own flake"
    );
}

#[test]
fn a_hive_the_app_never_read_runs_nothing() {
    let hive = Hive::new();
    let (runner, nix) = scripted(Ok(NODES));

    let problem = hive.check(&nix, "/srv/infra").unwrap_err();

    assert!(matches!(problem, FleetProblem::NotRead));
    assert!(runner.calls().is_empty());
}

#[test]
fn a_hive_that_fails_to_evaluate_is_a_failed_check() {
    let hive = Hive::new();
    let (runner, nix) = scripted(Err(BROKEN));
    hive.read_by_the_app("/srv/infra", "alpha");

    let problem = hive.check(&nix, "/srv/infra").unwrap_err();

    assert!(
        problem.to_string().contains("alpha has no system yet"),
        "{problem}"
    );
    assert!(!runner.calls().iter().any(|call| call.has_arg("exec")));
}

#[test]
fn an_old_colmena_checks_nothing() {
    let hive = Hive::new();
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success("Colmena 0.5.0\n"))]);
    hive.read_by_the_app("/srv/infra", "alpha");

    let problem = hive.check(&Nix::new(context), "/srv/infra").unwrap_err();

    assert!(matches!(problem, FleetProblem::Outdated(found) if found == "0.5.0"));
    assert_eq!(runner.calls().len(), 1);
}
