use std::sync::Arc;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_flake::SystemKind;

use super::*;
use crate::hub::test_support::console_lines;

const HIVE: &str = "\"v0.5\"";
const NO_HIVE: &str = "error: flake 'path:/flake' does not provide attribute \
    'packages.x86_64-linux.colmenaHive', 'legacyPackages.x86_64-linux.colmenaHive' or 'colmenaHive'";
const NODES: &str =
    r#"{"beta":{"targetHost":"192.0.2.12"},"alpha":{"targetHost":"192.0.2.11","tags":["web"]}}"#;

const GOOD: Answers = Answers {
    hive: Ok(HIVE),
    version: "Colmena 0.6.0\n",
    nodes: Ok(NODES),
};

#[derive(Clone, Copy)]
struct Answers {
    hive: Result<&'static str, &'static str>,
    version: &'static str,
    nodes: Result<&'static str, &'static str>,
}

fn scripted(answers: Answers) -> (Arc<ScriptedRunner>, Nix) {
    let (runner, context) = ScriptedRunner::start(move |call: &Call| {
        if call.program == "nix" {
            return Ok(answers.hive.map_or_else(failure, success));
        }

        if call.has_arg("--version") {
            return Ok(success(answers.version));
        }

        Ok(answers.nodes.map_or_else(failure, success))
    });

    (runner, Nix::new(context))
}

fn target(flake: &str) -> Target {
    Target {
        flake: flake.to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    }
}

fn stub(name: &str) -> Colmena {
    Colmena::new(PathBuf::from(format!("/stub/{name}/colmena")))
}

fn word(message: FleetMsg) -> String {
    match message {
        FleetMsg::Reset(reload) => format!("reset {reload:?}"),
        FleetMsg::Absent => "absent".to_owned(),
        FleetMsg::Detected => "detected".to_owned(),
        FleetMsg::Ready(found) => {
            let names: Vec<&str> = found.nodes.iter().map(|node| node.name.as_str()).collect();

            format!("ready {} {}", names.join(","), found.version)
        }
        FleetMsg::Failed(problem) => format!("failed {}", problem.kind()),
        FleetMsg::Checking(names) => format!("checking {}", names.join(",")),
        FleetMsg::Status(status) => format!("status {}", status.reach.len()),
        FleetMsg::Systems(_) => "systems".to_owned(),
        FleetMsg::Progress(states) => format!("progress {}", states.len()),
        FleetMsg::Deployed(outcome) => format!("deployed {outcome:?}"),
        FleetMsg::ReviewProgress(states) => format!("review progress {}", states.len()),
        FleetMsg::Reviewed(found) => format!("reviewed {:?}", found.outcome),
        FleetMsg::Records(records) => format!("records {}", records.len()),
        FleetMsg::Health(report) => format!("health {}", report.nodes.len()),
        FleetMsg::RolledBack { node, result } => format!("rolled back {node} {result:?}"),
        FleetMsg::Log(log) => format!("log {} {}", log.node, log.unit),
        FleetMsg::Upkeep(states) => format!("upkeep {}", states.len()),
        FleetMsg::UpkeepEnded(outcome) => format!("upkeep ended {outcome:?}"),
        FleetMsg::Bootstrapped(ended) => format!("bootstrapped {} {:?}", ended.node, ended.end),
    }
}

/// Each message as a short word, in the order they were reported.
fn read(nix: &Nix, flake: &str, colmena: Option<&Colmena>, cache: &Cache) -> Vec<String> {
    read_in(None, nix, flake, colmena, cache)
}

fn read_in(
    cache_root: Option<&Path>,
    nix: &Nix,
    flake: &str,
    colmena: Option<&Colmena>,
    cache: &Cache,
) -> Vec<String> {
    let seen = Mutex::new(Vec::new());
    let request = Request {
        cache,
        fingerprint: Some("abc"),
        cache_use: CacheUse::Reuse,
        records: None,
        cache_root,
    };

    read_fleet(
        nix,
        &target(flake),
        &|_| Ok(colmena.cloned()),
        &request,
        &|message| {
            lock(&seen).push(word(message));
        },
    );

    seen.into_inner().unwrap()
}

pub(super) fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("target"));

    (dir, cache)
}

fn colmena_calls(runner: &ScriptedRunner) -> Vec<Call> {
    runner
        .calls()
        .into_iter()
        .filter(|call| Path::new(&call.program).starts_with("/stub"))
        .collect()
}

#[test]
fn a_flake_without_a_hive_runs_no_colmena() {
    let (runner, nix) = scripted(Answers {
        hive: Err(NO_HIVE),
        ..GOOD
    });

    let (_dir, cache) = temp_cache();
    let known = drakeflake_evaluate::fleet_nodes(&cache, Some("old"), CacheUse::Reuse, || {
        Ok::<_, FleetProblem>(Vec::new())
    });

    assert_eq!(known.unwrap(), []);
    assert!(drakeflake_evaluate::is_hive(&cache));

    let seen = read(&nix, "path:/flake", Some(&stub("absent")), &cache);

    assert_eq!(seen, ["absent"]);
    assert!(colmena_calls(&runner).is_empty());
    assert!(!drakeflake_evaluate::is_hive(&cache));
}

#[test]
fn a_hive_lists_its_nodes_sorted_by_name() {
    let (runner, nix) = scripted(GOOD);
    let (_dir, cache) = temp_cache();

    let seen = read(&nix, "path:/flake", Some(&stub("ready")), &cache);

    assert_eq!(seen, ["detected", "ready alpha,beta 0.6.0", "records 0"]);

    let calls = colmena_calls(&runner);
    let eval = calls.iter().find(|call| call.has_arg("eval")).unwrap();
    assert_eq!(eval.cwd.as_deref(), Some(Path::new("/flake")));
}

#[test]
fn the_second_read_reuses_the_version_and_the_node_list() {
    let (runner, nix) = scripted(GOOD);
    let (_dir, cache) = temp_cache();

    read(&nix, "path:/flake", Some(&stub("twice")), &cache);
    let seen = read(&nix, "path:/flake", Some(&stub("twice")), &cache);

    assert_eq!(seen, ["detected", "ready alpha,beta 0.6.0", "records 0"]);
    assert_eq!(colmena_calls(&runner).len(), 2);
}

#[test]
fn a_missing_colmena_is_reported() {
    let (_, nix) = scripted(GOOD);
    let (_dir, cache) = temp_cache();

    assert_eq!(
        read(&nix, "path:/flake", None, &cache),
        ["detected", "failed missing"]
    );
}

#[test]
fn an_old_colmena_runs_nothing_but_the_version() {
    let (runner, nix) = scripted(Answers {
        version: "Colmena 0.5.0-pre\n",
        ..GOOD
    });

    let (_dir, cache) = temp_cache();

    let seen = read(&nix, "path:/flake", Some(&stub("old")), &cache);

    assert_eq!(seen, ["detected", "failed outdated"]);
    assert!(
        colmena_calls(&runner)
            .iter()
            .all(|call| call.has_arg("--version"))
    );
}

#[test]
fn an_unreadable_version_counts_as_outdated() {
    let (_, nix) = scripted(Answers {
        version: "something else",
        ..GOOD
    });

    let (_dir, cache) = temp_cache();

    assert_eq!(
        read(&nix, "path:/flake", Some(&stub("unreadable")), &cache),
        ["detected", "failed outdated"]
    );
}

#[test]
fn a_remote_flake_has_no_folder_for_colmena() {
    let (_, nix) = scripted(GOOD);
    let (_dir, cache) = temp_cache();

    assert_eq!(
        read(&nix, "github:example/hive", Some(&stub("remote")), &cache),
        ["detected", "failed not_local"]
    );
}

#[test]
fn a_failed_node_list_is_reported_and_not_cached() {
    let (_, nix) = scripted(Answers {
        nodes: Err("ERROR Failed to load the hive: Child process exited with error code: 102"),
        ..GOOD
    });

    let (_dir, cache) = temp_cache();

    assert_eq!(
        read(&nix, "path:/flake", Some(&stub("failing")), &cache),
        ["detected", "failed colmena"]
    );
    assert!(!drakeflake_evaluate::is_hive(&cache));
}

#[test]
fn a_broken_hive_output_is_reported() {
    let (runner, nix) = scripted(Answers {
        hive: Err("error: attribute 'nixpkgs' missing"),
        ..GOOD
    });

    let (_dir, cache) = temp_cache();

    assert_eq!(
        read(&nix, "path:/flake", Some(&stub("broken")), &cache),
        ["failed hive"]
    );
    assert!(colmena_calls(&runner).is_empty());
}

#[test]
fn problems_name_what_to_do() {
    assert_eq!(
        FleetProblem::Outdated("0.5.0-pre".into()).to_string(),
        "DrakeFlake needs colmena 0.6.0 or newer, found 0.5.0-pre."
    );
    assert!(
        FleetProblem::Missing
            .to_string()
            .contains("DRAKEFLAKE_COLMENA")
    );
}

#[test]
fn a_load_posts_the_stored_systems_after_the_node_list() {
    let (_, nix) = scripted(GOOD);
    let (_dir, cache) = temp_cache();

    drakeflake_evaluate::store_systems(&cache, "abc", &Systems::new());

    assert_eq!(
        read(&nix, "path:/flake", Some(&stub("stored")), &cache),
        ["detected", "ready alpha,beta 0.6.0", "records 0", "systems"]
    );
}

#[test]
fn a_read_hive_tells_the_tray_its_target() {
    let (_runner, nix) = scripted(GOOD);
    let (dir, cache) = temp_cache();

    assert_eq!(
        drakeflake_evaluate::fleet_target(Some(dir.path()), "/flake"),
        None
    );

    let colmena = stub("pointer");
    read_in(
        Some(dir.path()),
        &nix,
        "path:/flake",
        Some(&colmena),
        &cache,
    );

    assert_eq!(
        drakeflake_evaluate::fleet_target(Some(dir.path()), "/flake"),
        Some(target("path:/flake"))
    );
}

#[test]
fn a_read_for_an_older_load_stays_silent() {
    let (_runner, context) = ScriptedRunner::start(|_| Ok(failure(NO_HIVE)));
    let hub = Hub::with_context(context);
    let old = hub.session().generation();

    read_again(&hub, &hub.nix(), &target("path:/flake"), old);
    assert_eq!(hub.mail().fleet.take().len(), 1);

    hub.session().begin_load(None, |_| false);
    read_again(&hub, &hub.nix(), &target("path:/flake"), old);

    assert!(hub.mail().fleet.take().is_empty());
    assert_eq!(console_lines(&hub), Vec::<String>::new());
}

/// A profile link keeps its path when an update moves it to another colmena.
#[test]
fn a_link_to_a_newer_colmena_is_asked_again() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("colmena");
    let point_at = |name: &str| {
        let program = dir.path().join(name);
        std::fs::write(&program, "").unwrap();
        _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&program, &link).unwrap();
    };

    let colmena = Colmena::new(link.clone());
    let (_, old) = scripted(Answers {
        version: "Colmena 0.5.0\n",
        ..GOOD
    });

    let (_, new) = scripted(GOOD);

    point_at("old");
    assert!(matches!(
        supported_version(&old, &colmena),
        Err(FleetProblem::Outdated(_))
    ));

    point_at("new");
    assert_eq!(
        supported_version(&new, &colmena).unwrap().to_string(),
        "0.6.0"
    );
}
