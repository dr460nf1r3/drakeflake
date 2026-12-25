use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::read::read;

const ANSWER: &str = "\
warning: unknown setting 'lazy-trees'
these 3 derivations will be built:
  /nix/store/a-etc.drv
  /nix/store/b-zfs-kernel-2.5.0-7.3.10.drv
  /nix/store/c-nixos-system-alpha-27.05.drv
these 4 paths will be fetched (6.9 MiB download, 47.8 MiB unpacked):
  /nix/store/d-firefox-146.0
  /nix/store/e-openssl-3.5.9-bin
  /nix/store/f-openssl-3.5.9
  /nix/store/g-gcc-16.2.0
";

const RUNNING: &str = r#"{
  "/nix/store/1-nixos-system-alpha-26.11": {"narSize": 1, "references": ["/nix/store/2-firefox-145.0", "/nix/store/3-openssl-3.5.9", "/nix/store/4-zfs-kernel-2.4.0-7.3.9"]},
  "/nix/store/2-firefox-145.0": {"narSize": 1, "references": []},
  "/nix/store/3-openssl-3.5.9": {"narSize": 1, "references": []},
  "/nix/store/4-zfs-kernel-2.4.0-7.3.9": {"narSize": 1, "references": []}
}"#;

#[test]
fn a_dry_run_names_what_is_built_and_what_is_fetched() {
    let upcoming = Upcoming::parse(ANSWER);

    assert_eq!(upcoming.built.len(), 3);
    assert_eq!(upcoming.built[0].name, "etc");
    assert_eq!(upcoming.fetched.len(), 4);
    assert_eq!(upcoming.download, "6.9 MiB");
    assert_eq!(upcoming.unpacked, "47.8 MiB");
    assert_eq!(upcoming.unpacked_bytes(), Some(50_121_932));
    assert_eq!(Upcoming::default().unpacked_bytes(), None);
}

#[test]
fn a_single_path_is_worded_differently() {
    let upcoming = Upcoming::parse(
        "this path will be fetched (0.0 KiB download, 1.0 KiB unpacked):\n  /nix/store/d-a-1\n",
    );

    assert_eq!(upcoming.fetched.len(), 1);
    assert_eq!(upcoming.download, "0.0 KiB");
    assert_eq!(Upcoming::parse(""), Upcoming::default());
}

#[test]
fn only_other_versions_of_running_packages_are_changes() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(RUNNING))]);
    let running = read(
        &exec,
        &["/nix/store/1-nixos-system-alpha-26.11".into()],
        None,
    )
    .unwrap();

    let change = |name: &str, old: &str, new: &str, built| Change {
        name: name.to_owned(),
        old: vec![old.to_owned()],
        new: vec![new.to_owned()],
        built,
    };

    assert_eq!(
        Upcoming::parse(ANSWER).changes(&running),
        [
            change("firefox", "145.0", "146.0", false),
            change("nixos-system-alpha", "26.11", "27.05", true),
            change("zfs-kernel", "2.4.0-7.3.9", "2.5.0-7.3.10", true),
        ]
    );
}

#[test]
fn every_built_name_keeps_its_derivation() {
    let upcoming = Upcoming::parse(ANSWER);

    assert_eq!(
        upcoming.derivations,
        [
            "/nix/store/a-etc.drv",
            "/nix/store/b-zfs-kernel-2.5.0-7.3.10.drv",
            "/nix/store/c-nixos-system-alpha-27.05.drv"
        ]
    );
}
