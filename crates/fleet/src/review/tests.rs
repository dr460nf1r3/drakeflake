use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::testing::path;

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";
const BUILT: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
/// nix colours the size also when its output is a pipe.
const DIFF: &str =
    "nginx: 1.26.2 → 1.27.3, \u{1b}[31;1m+120.4 KiB\u{1b}[0m\nlinux: 6.12.7 → 6.12.8\n";

fn everywhere(_: &StorePath) -> bool {
    true
}

fn nowhere(_: &StorePath) -> bool {
    false
}

#[test]
fn a_node_that_built_here_lists_what_changes() {
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success(DIFF))]);
    let (running, built) = (path(RUNNING), path(BUILT));
    let systems = Systems {
        running: Some(&running),
        built: &built,
        built_on: BuiltOn::ThisMachine,
        here: &everywhere,
    };

    let found = review(&context, Path::new("/srv/hive"), &systems);

    assert_eq!(
        found,
        Review::Changes {
            lines: vec![
                "nginx: 1.26.2 → 1.27.3, +120.4 KiB".to_owned(),
                "linux: 6.12.7 → 6.12.8".to_owned()
            ],
            cut: Cut::Whole,
        }
    );

    let call = &runner.calls()[0];

    assert_eq!(call.program, "nix");
    assert_eq!(call.cwd.as_deref(), Some(Path::new("/srv/hive")));
    assert_eq!(
        call.args,
        diff_args(&running, &built)
            .iter()
            .map(Into::into)
            .collect::<Vec<std::ffi::OsString>>()
    );
}

#[test]
fn a_node_that_runs_the_built_system_has_no_changes_and_runs_nothing() {
    let (runner, context) = ScriptedRunner::answering(Vec::new());
    let built = path(BUILT);
    let systems = Systems {
        running: Some(&built),
        built: &built,
        built_on: BuiltOn::ThisMachine,
        here: &nowhere,
    };

    let found = review(&context, Path::new("/srv/hive"), &systems);

    assert_eq!(
        found,
        Review::Changes {
            lines: Vec::new(),
            cut: Cut::Whole
        }
    );
    assert!(runner.calls().is_empty());
}

#[test]
fn systems_outside_this_store_are_not_comparable() {
    let (runner, context) = ScriptedRunner::answering(Vec::new());
    let (old, built) = (path(RUNNING), path(BUILT));
    let only_built = |found: &StorePath| found.as_str() == BUILT;

    let cases = [
        Systems {
            running: None,
            built: &built,
            built_on: BuiltOn::ThisMachine,
            here: &everywhere,
        },
        Systems {
            running: Some(&old),
            built: &built,
            built_on: BuiltOn::Node,
            here: &nowhere,
        },
        Systems {
            running: Some(&old),
            built: &built,
            built_on: BuiltOn::ThisMachine,
            here: &nowhere,
        },
        Systems {
            running: Some(&old),
            built: &built,
            built_on: BuiltOn::ThisMachine,
            here: &only_built,
        },
    ];

    let found: Vec<Review> = cases
        .iter()
        .map(|systems| review(&context, Path::new("/srv/hive"), systems))
        .collect();

    assert_eq!(
        found,
        [
            Review::NotComparable(NotComparable::RunningUnknown),
            Review::NotComparable(NotComparable::BuiltElsewhere(None)),
            Review::NotComparable(NotComparable::BuiltMissing),
            Review::NotComparable(NotComparable::RunningElsewhere),
        ]
    );

    assert!(runner.calls().is_empty());
}

#[test]
fn a_failing_nix_says_why_with_its_error_line() {
    let (_runner, context) = ScriptedRunner::answering(vec![Ok(failure(
        "warning: something\nerror: path '/nix/store/x' is not valid\n",
    ))]);

    let (running, built) = (path(RUNNING), path(BUILT));
    let systems = Systems {
        running: Some(&running),
        built: &built,
        built_on: BuiltOn::ThisMachine,
        here: &everywhere,
    };

    assert_eq!(
        review(&context, Path::new("/srv/hive"), &systems),
        Review::NotComparable(NotComparable::Nix(
            "path '/nix/store/x' is not valid".to_owned()
        ))
    );
}

/// The lines come from package names in the closure, so escape sequences are dropped.
#[test]
fn long_output_is_cut_and_escape_sequences_dropped() {
    let rest = (0..MAX_CHANGE_LINES)
        .map(|index| format!("package-{index}: 1 → 2"))
        .collect::<Vec<_>>()
        .join("\n");

    let stdout = format!("\u{1b}[31mzlib\u{1b}[0m: 1.3\u{7} → 1.3.1\n{rest}\n");

    let (lines, cut) = changes_of(stdout.lines());

    assert_eq!(lines.len(), MAX_CHANGE_LINES);
    assert_eq!(lines[0], "zlib: 1.3 → 1.3.1");
    assert_eq!(cut, Cut::AtLimit);
}
