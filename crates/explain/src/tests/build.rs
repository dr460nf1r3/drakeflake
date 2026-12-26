use super::*;

const WAYS: [&str; 3] = ["nix-terminal", "lix-terminal", "nh"];

#[test]
fn a_wrong_hash_gives_both_hashes() {
    for way in WAYS {
        let Cause::HashMismatch {
            derivation,
            specified,
            got,
        } = cause_of(&format!("hash.{way}"))
        else {
            panic!("{way}");
        };

        assert!(derivation.contains("-drakeflake-demo"), "{derivation}");
        assert_eq!(
            specified,
            "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
        );
        assert_eq!(got, "sha256-mOpuTyFvL7S2n/+bOkSELDhobKaF8/VdxIxdP7EQe+Q=");
    }

    assert_unknown("error: NAR hash mismatch in input 'x' (y), expected 'a', got 'b'");
}

#[test]
fn a_failed_builder_is_the_cause_and_not_the_system_that_needs_it() {
    for way in WAYS.into_iter().chain(["rom"]) {
        let Cause::BuilderFailed { derivation, log } = cause_of(&format!("builder.{way}")) else {
            panic!("{way}");
        };

        assert!(
            derivation.ends_with("-drakeflake-demo-1.0.drv"),
            "{derivation}"
        );
        assert_eq!(log, ["compiling", "main.c:3: error: expected x"]);
    }
}

/// The daemon of Lix has a sentence of its own, put together here from the texts in its library.
#[test]
fn the_daemon_of_lix_is_understood() {
    let output = "error: builder for '/nix/store/a-demo-1.0.drv' failed with exit code 1;\n       last 1 log lines:\n       > boom\n       For full logs, run:\n         nix log /nix/store/a-demo-1.0.drv\nerror: 1 dependencies of derivation '/nix/store/b-system.drv' failed to build\n";

    assert_eq!(
        explain(output),
        Some(Cause::BuilderFailed {
            derivation: "/nix/store/a-demo-1.0.drv".to_owned(),
            log: vec!["boom".to_owned()],
        })
    );
}

#[test]
fn a_dependency_that_failed_is_never_a_cause() {
    let output = "error: Cannot build '/nix/store/b-system.drv'.\n       Reason: 2 dependencies failed.\n       Output paths:\n         /nix/store/c-system\n";

    assert_eq!(explain(output), None);
}

#[test]
fn a_collision_names_both_paths() {
    for way in WAYS {
        let Cause::Collision { paths } = cause_of(&format!("collision.{way}")) else {
            panic!("{way}");
        };

        assert_eq!(paths.len(), 2);
        assert!(
            paths
                .iter()
                .all(|path| path.starts_with("/nix/store/") && path.ends_with("/bin/x"))
        );
    }
}

#[test]
fn the_older_wording_of_a_collision_is_understood() {
    let output = "error: Cannot build '/nix/store/a-path.drv'.\n       Reason: builder failed with exit code 25.\n       Last 1 log lines:\n       > pkgs.buildEnv error: collision between `/nix/store/b-x/bin/x' and `/nix/store/c-x/bin/x'\n";

    assert_eq!(
        explain(output),
        Some(Cause::Collision {
            paths: vec![
                "/nix/store/b-x/bin/x".to_owned(),
                "/nix/store/c-x/bin/x".to_owned()
            ]
        })
    );
}

#[test]
fn a_full_disk_comes_before_the_builder_that_hit_it() {
    for way in WAYS {
        assert_eq!(cause_of(&format!("disk.{way}")), Cause::DiskFull);
    }
}

#[test]
fn a_source_that_cannot_be_fetched_names_the_host() {
    for way in WAYS {
        assert_eq!(
            cause_of(&format!("download.{way}")),
            Cause::Network {
                host: "no-such-host.invalid".to_owned(),
                status: None,
            }
        );
    }
}

#[test]
fn a_failed_download_of_nix_names_the_host_and_the_status() {
    for (output, status) in [
        (
            "error: unable to download 'https://api.github.com/repos/a/b/commits/HEAD': HTTP error 403",
            Some(403),
        ),
        (
            "error: unable to download 'https://user@api.github.com/x': HTTP error 404 ()",
            Some(404),
        ),
        (
            "error: Failed to open archive (Source threw exception: error: unable to download 'https://api.github.com/x': Could not connect to server (7) failed)",
            None,
        ),
    ] {
        assert_eq!(
            explain(output),
            Some(Cause::Network {
                host: "api.github.com".to_owned(),
                status,
            })
        );
    }

    assert_unknown("error: unable to download the file");
}
