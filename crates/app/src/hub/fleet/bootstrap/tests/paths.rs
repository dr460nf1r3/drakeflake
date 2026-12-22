//! Paths and links of an install: what counts as inside the flake, and the exact argument.

use super::*;

#[test]
fn a_hardware_config_outside_the_flake_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("flake");
    std::fs::create_dir_all(&flake).unwrap();
    let (options, run) = facter_in(dir.path());

    let refused = asked(&flake, request("alpha", "192.0.2.10", options, run))
        .job()
        .err()
        .unwrap();

    assert!(refused.contains("inside the flake folder"), "{refused}");
}

#[test]
fn a_link_out_of_the_flake_does_not_pass_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("flake");
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&flake).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, flake.join("hosts")).unwrap();
    let (options, run) = facter_in(&flake);

    let refused = asked(&flake, request("alpha", "192.0.2.10", options, run))
        .job()
        .err()
        .unwrap();

    assert!(refused.contains("inside the flake folder"), "{refused}");
}

/// The page keys its flake by the folder as it was opened, which can be a link.
#[test]
fn the_flake_key_of_a_linked_folder_is_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    let link = dir.path().join("link");
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let asked = asked(
        &link,
        request(
            "alpha",
            "192.0.2.10",
            BootstrapOptions::default(),
            PerRun::default(),
        ),
    );

    let job = asked.job().unwrap();

    let ended = bootstrapped(&asked, BootstrapEnd::NotStarted(String::new()));

    assert!(matches!(ended, FleetMsg::Bootstrapped(ended) if ended.flake == flake_key(&link)));
    assert_eq!(job.dir, real.canonicalize().unwrap());
}

#[test]
fn a_hardware_config_that_links_out_of_the_flake_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("flake");
    let outside = dir.path().join("facter.json");
    let (options, run) = facter_in(&flake);
    std::fs::create_dir_all(flake.join("hosts/alpha")).unwrap();
    std::fs::write(&outside, "{ }").unwrap();
    std::os::unix::fs::symlink(&outside, &run.hardware_path).unwrap();

    let refused = asked(&flake, request("alpha", "192.0.2.10", options, run))
        .job()
        .err()
        .unwrap();

    assert!(refused.contains("inside the flake folder"), "{refused}");
}

/// A second install writes over the file of the first.
#[test]
fn an_existing_hardware_config_keeps_its_exact_path() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().canonicalize().unwrap();
    let (options, run) = facter_in(&flake);
    let path = run.hardware_path.clone();
    std::fs::create_dir_all(flake.join("hosts/alpha")).unwrap();
    std::fs::write(&path, "{ }").unwrap();

    let asked = asked(&flake, request("alpha", "192.0.2.10", options, run));
    let job = asked.job().unwrap();

    assert!(job.args.contains(&path), "{:?}", job.args);
}
