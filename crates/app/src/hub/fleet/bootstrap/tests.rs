mod old_system;
mod paths;

use drakeflake_fleet::DEFAULT_SSH_PORT;

use super::*;
use crate::hub::test_support::{
    Told, cancelling_hub, console_lines, hub_with, local_target, system_until_finished,
};

/// The fixture's stub. It records its arguments, prints scripted lines and never reaches a host.
fn stub() -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiveflake/stub/nixos-anywhere"
    ))
}

/// A node without a `targetHost`, so no status check runs after the stub.
fn node(name: &str) -> Node {
    Node {
        name: name.to_owned(),
        disks: vec!["/dev/vda".to_owned()],
        ..Node::default()
    }
}

fn request(name: &str, host: &str, options: BootstrapOptions, run: PerRun) -> BootstrapRequest {
    BootstrapRequest {
        node: node(name),
        local_host: None,
        target: BootstrapTarget::new(host, "root", DEFAULT_SSH_PORT).unwrap(),
        options,
        run,
    }
}

fn facter_in(dir: &Path) -> (BootstrapOptions, PerRun) {
    let options = BootstrapOptions {
        hardware_config: HardwareConfig::NixosFacter,
        ..BootstrapOptions::default()
    };

    let run = PerRun {
        hardware_path: dir
            .join("hosts/alpha/facter.json")
            .to_string_lossy()
            .into_owned(),
        ..PerRun::default()
    };

    (options, run)
}

fn asked(dir: &Path, request: BootstrapRequest) -> Asked {
    Asked::new(dir.to_path_buf(), request).unwrap()
}

/// Runs the job with the stub and returns the Console lines and what the page was told.
fn ran(dir: &Path, request: BootstrapRequest) -> (Outcome, Vec<String>, Vec<Bootstrapped>) {
    let hub = Arc::new(Hub::default());
    let asked = asked(dir, request);
    let job = asked.job().unwrap();
    let told = Told::default();
    let report = told.report();

    let outcome = Exclusive::detached(&hub).bootstrap_with(&stub(), &job, &report);

    (outcome, console_lines(&hub), installs(&told))
}

fn installs(told: &Told) -> Vec<Bootstrapped> {
    told.take()
        .into_iter()
        .filter_map(|message| {
            let FleetMsg::Bootstrapped(ended) = message else {
                return None;
            };

            Some(ended)
        })
        .collect()
}

#[test]
fn the_console_shows_the_exact_argv_and_the_hardware_config_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().canonicalize().unwrap();
    let (options, run) = facter_in(&flake);
    let hardware = flake.join("hosts/alpha/facter.json");

    let (outcome, lines, ended) = ran(&flake, request("alpha", "192.0.2.10", options, run));

    let echoed = format!(
        "$ {} --generate-hardware-config nixos-facter {} --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.10",
        stub().display(),
        hardware.display()
    );

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(lines.contains(&echoed), "{lines:#?}");
    assert!(hardware.exists());
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Add it to git") && line.contains("facter.json")),
        "{lines:#?}"
    );
    assert_eq!(
        ended,
        [Bootstrapped {
            flake: flake_key(&flake),
            node: "alpha".to_owned(),
            end: BootstrapEnd::Ran {
                outcome: Outcome::Succeeded,
                wiped: true,
                replaced: true,
                hardware: Some(hardware),
            },
        }]
    );
}

#[test]
fn a_failed_run_keeps_no_hardware_config() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().canonicalize().unwrap();
    let (options, run) = facter_in(&flake);

    let (outcome, _, ended) = ran(&flake, request("gamma", "192.0.2.12", options, run));

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(ended.len(), 1);
    assert!(ended.iter().all(|ended| matches!(
        ended.end,
        BootstrapEnd::Ran {
            outcome: _,
            wiped: false,
            replaced: false,
            hardware: None
        }
    )));
}

#[test]
fn a_target_that_is_this_machine_never_starts_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().canonicalize().unwrap();

    for host in ["localhost", "127.0.0.1", "[::1]"] {
        let (outcome, lines, ended) = ran(
            &flake,
            request(
                "alpha",
                host,
                BootstrapOptions::default(),
                PerRun::default(),
            ),
        );

        assert_eq!(outcome, Outcome::Failed, "{host}");
        assert!(
            lines.iter().all(|line| !line.starts_with("$ ")),
            "{lines:#?}"
        );
        assert!(
            lines.iter().any(|line| line.contains("is this machine")),
            "{lines:#?}"
        );
        assert!(
            ended
                .iter()
                .all(|ended| matches!(ended.end, BootstrapEnd::NotStarted(_)))
        );
    }
}

/// Loopback stands in for an address of an interface, and 192.0.2.0/24 belongs to no machine.
#[test]
fn only_an_own_address_can_be_bound() {
    assert!(has_address("127.0.0.1".parse().unwrap()));
    assert!(!has_address("192.0.2.12".parse().unwrap()));
}

#[test]
fn the_node_of_this_machine_is_refused_before_a_job_exists() {
    let dir = tempfile::tempdir().unwrap();
    let asked = BootstrapRequest {
        local_host: Some("delta".to_owned()),
        ..request(
            "delta",
            "192.0.2.14",
            BootstrapOptions::default(),
            PerRun::default(),
        )
    };

    let refused = Asked::new(dir.path().to_path_buf(), asked).err().unwrap();

    assert!(refused.to_string().contains("is this machine"), "{refused}");
}

#[test]
fn a_bootstrap_needs_a_loaded_local_flake() {
    let hub = Arc::new(Hub::default());

    let refused = bootstrap(
        &hub,
        request(
            "alpha",
            "192.0.2.10",
            BootstrapOptions::default(),
            PerRun::default(),
        ),
    );

    assert!(refused.is_err());
}

/// A save while nixos-anywhere runs loads the flake again, and the end must still reach the page.
#[test]
fn the_end_of_an_install_is_posted_after_a_new_load() {
    let hub = hub_with(Some(local_target(Path::new("/flake"))));
    let report = install_reporter(&hub);
    hub.session().begin_load(None, |_| true);

    report(FleetMsg::Checking(vec!["alpha".to_owned()]));
    report(FleetMsg::Bootstrapped(Bootstrapped {
        flake: "/flake".to_owned(),
        node: "alpha".to_owned(),
        end: BootstrapEnd::Ran {
            outcome: Outcome::Succeeded,
            wiped: true,
            replaced: true,
            hardware: None,
        },
    }));

    assert!(matches!(
        hub.mail().fleet.take().as_slice(),
        [FleetMsg::Bootstrapped(ended)] if ended.node == "alpha"
    ));
}

/// Cancels the run, then runs `step` with the job of alpha.
fn cancelled(
    hub: &Arc<Hub>,
    step: impl FnOnce(&Exclusive, &Job<'_>, &Report) -> Outcome,
) -> (Outcome, Vec<Bootstrapped>) {
    let dir = tempfile::tempdir().unwrap();
    let asked = asked(
        dir.path(),
        request(
            "alpha",
            "192.0.2.10",
            BootstrapOptions::default(),
            PerRun::default(),
        ),
    );

    let job = asked.job().unwrap();

    let told = Told::default();

    let run = Exclusive::detached(hub);
    run.request_cancel();
    let outcome = step(&run, &job, &told.report());
    let ended = installs(&told);

    (outcome, ended)
}

#[test]
fn a_cancel_while_the_program_is_located_is_no_failure() {
    let (outcome, ended) = cancelled(&cancelling_hub(), Exclusive::bootstrap);

    assert_eq!(outcome, Outcome::Cancelled);
    assert!(
        ended
            .iter()
            .all(|ended| matches!(ended.end, BootstrapEnd::NotStarted(_)))
    );
}

#[test]
fn a_cancel_before_the_program_starts_runs_nothing() {
    let hub = Arc::new(Hub::default());

    let (outcome, ended) = cancelled(&hub, |run, job, report| {
        run.bootstrap_with(&stub(), job, report)
    });

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(ended.len(), 1);
    assert!(
        ended
            .iter()
            .all(|ended| matches!(ended.end, BootstrapEnd::NotStarted(_)))
    );
    assert!(
        console_lines(&hub)
            .iter()
            .all(|line| !line.starts_with("$ ")),
        "nixos-anywhere was started"
    );
}

/// The links are read inside the operation, so the page learns of a refusal from the end.
#[test]
fn a_refusal_inside_the_operation_reaches_the_page_and_the_console() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("flake");
    std::fs::create_dir_all(&flake).unwrap();
    let (options, run) = facter_in(dir.path());
    let hub = hub_with(Some(local_target(&flake)));

    bootstrap(&hub, request("alpha", "192.0.2.10", options, run)).unwrap();
    system_until_finished(&hub);

    let told = hub.mail().fleet.take();
    let [FleetMsg::Bootstrapped(ended)] = told.as_slice() else {
        panic!("{told:?}");
    };

    assert_eq!(ended.flake, flake_key(&flake));
    assert!(
        matches!(&ended.end, BootstrapEnd::NotStarted(why) if why.contains("inside the flake folder")),
        "{ended:?}"
    );
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("inside the flake folder"))
    );
}
