use std::sync::Arc;

use drakeflake_exec::testing::ScriptedRunner;
use drakeflake_exec::{Captured, ExecError};

use super::*;

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-beta-test";
const BUILT: &str = "/nix/store/4c7lggagsgzn3d3rsyzq3sgin5qkl3hj-nixos-system-beta";

type Reply = Result<Captured, ExecError>;

fn exit(code: i32, stderr: &str) -> Captured {
    Captured::new(Some(code), Vec::new(), stderr.to_owned())
}

fn reviewed(reply: Reply) -> (Arc<ScriptedRunner>, Review) {
    let (runner, context) = ScriptedRunner::answering(vec![reply]);
    let node = "beta".parse().unwrap();
    let running = RUNNING.parse().unwrap();
    let built = BUILT.parse().unwrap();
    let request = RemoteDiff {
        flake_dir: Path::new("/srv/hive"),
        node: &node,
        running: &running,
        built: &built,
        timeout: Duration::from_secs(10),
        ssh_config: None,
    };

    let found = Colmena::new("colmena".into()).review_on_node(&context, &request);

    (runner, found)
}

#[test]
fn the_node_compares_the_two_systems() {
    let (runner, _) = reviewed(Ok(exit(0, " beta | Succeeded")));
    let call = &runner.calls()[0];

    assert_eq!(call.arg_after("--on"), Some("beta"));
    assert_eq!(
        call.arg_after("--").unwrap(),
        format!(
            "'nix' '--extra-experimental-features' 'nix-command' 'store' 'diff-closures' \
             '{RUNNING}' '{BUILT}'"
        )
    );
}

#[test]
fn warnings_and_other_nodes_are_no_changes() {
    let (_, found) = reviewed(Ok(exit(
        0,
        " INFO Using flake: path:/srv/hive
 beta | Warning: Permanently added '192.0.2.12' (ED25519) to the list of known hosts.
 beta | warning: unknown setting 'eval-cores'
 beta | nginx: 1.26.2 → 1.27.3, \u{1b}[31;1m+120.4 KiB\u{1b}[0m
 beta | openssl: \u{1b}[32;1m-44.5 MiB\u{1b}[0m
alpha | not ours
 beta | linux: 6.12.7 → 6.12.8
 beta | Succeeded",
    )));

    let Review::Changes { lines, cut: _ } = found else {
        panic!("{found:?}");
    };

    assert_eq!(
        lines,
        [
            "nginx: 1.26.2 → 1.27.3, +120.4 KiB",
            "openssl: -44.5 MiB",
            "linux: 6.12.7 → 6.12.8"
        ]
    );
}

#[test]
fn a_node_that_cannot_compare_says_why() {
    let cases = [
        (
            Ok(exit(
                1,
                " beta | ssh: connect to host 192.0.2.12 port 2222: Connection timed out
 beta | Failed: Child process exited with error code: 255
ERROR -----",
            )),
            "ssh: connect to host 192.0.2.12 port 2222: Connection timed out",
        ),
        (
            Ok(exit(
                1,
                " beta | warning: unknown setting 'eval-cores'
 beta | error: path '/nix/store/x' is not valid
 beta | Failed: Child process exited with error code: 1",
            )),
            "path '/nix/store/x' is not valid",
        ),
        (
            Ok(exit(1, "error: attribute 'beta' missing\nERROR -----")),
            "attribute 'beta' missing",
        ),
        (Ok(exit(0, "")), "nix store diff-closures failed."),
        (
            Err(ExecError::Failed("no such program".to_owned())),
            "no such program",
        ),
    ];

    for (reply, expected) in cases {
        let (_, found) = reviewed(reply);

        let Review::NotComparable(NotComparable::BuiltElsewhere(Some(cause))) = found else {
            panic!("{found:?}");
        };

        assert!(cause.contains(expected), "{cause:?} lacks {expected:?}");
    }
}
