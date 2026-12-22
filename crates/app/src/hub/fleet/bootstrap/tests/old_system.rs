use drakeflake_fleet::{RollbackGoal, RollbackRecord, WrittenBy};

use super::*;

fn record() -> RollbackRecord {
    let system = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";

    RollbackRecord {
        running: system.parse().unwrap(),
        boot_default: system.parse().unwrap(),
        goal: RollbackGoal::Switch,
        recorded_at: 1_797_000_000,
        written_by: WrittenBy::LastDeploy,
    }
}

/// Installs alpha at `host` with a record for alpha, beta and gamma, and returns the nodes that keep one.
fn kept_after(host: &str, options: BootstrapOptions) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    let file = RecordFile::for_hub(hub.caches()).unwrap();
    let flake = flake_key(dir.path());

    file.update(&flake, |records| {
        for node in ["alpha", "beta", "gamma"] {
            records.insert(&flake, &node.parse().unwrap(), record());
        }
    })
    .unwrap();

    let asked = asked(
        dir.path(),
        request("alpha", host, options, PerRun::default()),
    );

    let job = asked.job().unwrap();
    let told = Told::default();
    Exclusive::detached(&hub).bootstrap_with(&stub(), &job, &told.report());

    file.of_flake(&flake).into_keys().collect()
}

#[test]
fn an_install_drops_the_roll_back_record_of_its_node_only() {
    assert_eq!(
        kept_after("192.0.2.10", BootstrapOptions::default()),
        ["beta", "gamma"]
    );
}

#[test]
fn a_failed_install_or_a_booted_installer_keeps_every_record() {
    let every = ["alpha", "beta", "gamma"];
    let kexec_only = serde_json::from_str(r#"{ "phases": ["kexec"] }"#).unwrap();

    assert_eq!(kept_after("192.0.2.12", BootstrapOptions::default()), every);
    assert_eq!(kept_after("192.0.2.10", kexec_only), every);
}
