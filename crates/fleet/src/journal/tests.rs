use drakeflake_exec::testing::{ScriptedRunner, failure as failed};
use drakeflake_units::MAX_LOG_BYTES;

use super::*;

fn alpha() -> NodeName {
    "alpha".parse().unwrap()
}

fn unit(name: &str) -> UnitName {
    name.parse().unwrap()
}

#[test]
fn the_remote_command_is_one_quoted_word() {
    let args = journal_args(&alpha(), &unit("nginx.service"), 50);

    assert_eq!(
        args,
        [
            "--color",
            "never",
            "exec",
            "--verbose",
            "--on",
            "alpha",
            "--",
            "'journalctl' '-u' 'nginx.service' '-n' '50' '--no-pager' '-o' 'short-iso'",
        ]
    );
}

/// systemd allows `\` in unit names, which the node's shell must not read as an escape.
#[test]
fn a_unit_name_with_an_escape_stays_one_word() {
    let args = journal_args(
        &alpha(),
        &unit(r"systemd-fsck@dev-disk-by\x2dlabel-root.service"),
        10,
    );

    assert!(
        args.last()
            .unwrap()
            .contains(r"'systemd-fsck@dev-disk-by\x2dlabel-root.service'"),
        "{args:?}"
    );
}

#[test]
fn a_unit_name_that_could_be_an_option_or_a_command_never_parses() {
    for name in [
        "-x.service",
        "a b.service",
        "a;reboot.service",
        "a'b.service",
        "nginx",
    ] {
        assert!(name.parse::<UnitName>().is_err(), "{name}");
    }
}

#[test]
fn the_log_keeps_the_lines_of_the_node_only() {
    let output = [
        " INFO Using flake: path:/flake",
        "alpha | 2026-12-21T10:00:00+0000 alpha nginx[812]: started",
        " beta | not ours",
        "alpha | 2026-12-21T10:00:01+0000 alpha nginx[812]: <b>failed</b>",
        "alpha | Succeeded",
    ];

    assert_eq!(
        journal_of(&alpha(), output, true),
        Journal::Lines {
            text: "2026-12-21T10:00:00+0000 alpha nginx[812]: started\n\
                   2026-12-21T10:00:01+0000 alpha nginx[812]: <b>failed</b>"
                .to_owned(),
            cut: Cut::Whole,
        }
    );
}

#[test]
fn a_user_without_journal_access_is_told_so() {
    let output = [
        "alpha | Hint: You are currently not seeing messages from other users and the system.",
        "alpha |       Users in groups 'adm', 'systemd-journal', 'wheel' can see all messages.",
        "alpha | -- No entries --",
        "alpha | Succeeded",
    ];

    assert_eq!(journal_of(&alpha(), output, true), Journal::NoAccess);
}

#[test]
fn a_journal_that_no_file_may_be_read_of_is_no_access() {
    let output = [
        "alpha | No journal files were opened due to insufficient permissions.",
        "alpha | Failed: Child process exited with error code: 1",
    ];

    assert_eq!(journal_of(&alpha(), output, false), Journal::NoAccess);
}

#[test]
fn a_unit_that_logs_the_same_words_keeps_its_log() {
    let entry = "2026-12-21T10:00:00+0000 alpha backup[812]: insufficient permissions";
    let line = format!("alpha | {entry}");

    assert_eq!(
        journal_of(&alpha(), [line.as_str(), "alpha | Succeeded"], true),
        Journal::Lines {
            text: entry.to_owned(),
            cut: Cut::Whole,
        }
    );
}

#[test]
fn an_offline_node_is_unreachable() {
    let output = [
        "alpha | ssh: connect to host 192.0.2.11 port 22: Connection timed out",
        "alpha | Failed: Child process exited with error code: 255",
    ];

    assert_eq!(journal_of(&alpha(), output, false), Journal::Unreachable);
}

/// colmena evaluates the hive first, so a broken hive says nothing about the node.
#[test]
fn a_run_that_reached_no_node_is_an_error_of_the_hive() {
    let (_, context) = ScriptedRunner::answering(vec![Ok(failed(
        "error: attribute 'alpha' missing\nERROR -----",
    ))]);

    let request = JournalRequest {
        flake_dir: Path::new("/flake"),
        node: &alpha(),
        unit: &unit("nginx.service"),
        lines: 50,
        timeout: Duration::from_secs(10),
        ssh_config: None,
    };

    let found = Colmena::new("/stub/colmena".into()).journal(&context, &request);

    assert!(
        matches!(&found, Err(FleetError::Failed(text)) if text == "attribute 'alpha' missing"),
        "{found:?}"
    );
}

#[test]
fn another_failure_keeps_the_last_line() {
    let output = [
        "alpha | Failed to add match 'x.service': Invalid argument",
        "alpha | Failed: Child process exited with error code: 1",
    ];

    assert_eq!(
        journal_of(&alpha(), output, false),
        Journal::Failed(Some(
            "Failed to add match 'x.service': Invalid argument".to_owned()
        ))
    );
}

/// The newest entries come last and say why the unit failed.
#[test]
fn a_long_log_keeps_its_last_whole_lines() {
    let old = format!("alpha | old {}", "x".repeat(MAX_LOG_BYTES));
    let last = format!("last {}", "y".repeat(100));
    let new = format!("alpha | {last}");
    let output = [old.as_str(), "alpha | next to last", new.as_str()];

    assert_eq!(
        journal_of(&alpha(), output, true),
        Journal::Lines {
            text: format!("next to last\n{last}"),
            cut: Cut::AtLimit,
        }
    );
}

#[test]
fn a_failure_line_is_plain_and_short() {
    let line = format!("alpha | \u{1b}[31mred\u{1b}[0m{}", "x".repeat(10_000));
    let output = [
        line.as_str(),
        "alpha | Failed: Child process exited with error code: 1",
    ];

    let Journal::Failed(Some(text)) = journal_of(&alpha(), output, false) else {
        panic!("no failure line");
    };

    assert!(text.starts_with("redx"));
    assert_eq!(text.len(), 200);
}

#[test]
fn a_long_log_is_cut_on_a_char_boundary() {
    let line = format!("alpha | {}", "ä".repeat(MAX_LOG_BYTES));
    let Journal::Lines { text, cut } = journal_of(&alpha(), [line.as_str()], true) else {
        panic!("no log");
    };

    assert_eq!(cut, Cut::AtLimit);
    assert!(text.len() <= MAX_LOG_BYTES);
    assert!(text.chars().all(|ch| ch == 'ä'));
}

/// `colmena exec --verbose` prints an empty line for the node before the command's output.
#[test]
fn the_empty_line_colmena_adds_is_not_part_of_the_log() {
    let output = [
        "alpha | ",
        "alpha | 2026-12-21T10:00:00+0000 alpha nginx[812]: started",
        "alpha | Succeeded",
    ];

    assert_eq!(
        journal_of(&alpha(), output, true),
        Journal::Lines {
            text: "2026-12-21T10:00:00+0000 alpha nginx[812]: started".to_owned(),
            cut: Cut::Whole,
        }
    );
}
