use super::*;

const FOOTER: &str = "ERROR -----\nERROR Operation failed with error: Child process exited with error code: 1\nHint: Backtrace available - Use `RUST_BACKTRACE=1` environment variable to display a backtrace";

#[test]
fn the_summary_names_the_error_line_and_not_the_tail() {
    let assertion = format!(
        "warning: Git tree '/srv/hive' is dirty\n\
         error:\n       … while evaluating the attribute 'alpha'\n\n\
         error: expected a Boolean but found null: null\n\n\
         at /srv/hive/hosts/alpha.nix:501:7:\n\
         \x20  500|     {{\n\
         \x20  501|       message = ''\n\
         {FOOTER}"
    );

    // Recorded from a throw whose text starts with a line break, as NixOS assertions do.
    let failed_assertions = format!(
        "error:\n       … while evaluating the attribute 'toplevel'\n         at /srv/hive/flake.nix:1:13:\n\n       \
         (stack trace truncated; use '--show-trace' to show the full, detailed trace)\n\n       \
         error:\n       Failed assertions:\n       - alpha needs a disk\n       - alpha needs a user\n{FOOTER}"
    );

    let several = "error: beta has no address yet\n\nerror: alpha has no system yet\n";
    let continued = "error: attribute 'web' missing\n       at /srv/hive/flake.nix:12:5\n       did you mean 'www'?\n\n       12| x\n";

    let cases = [
        (
            assertion.as_str(),
            Some("expected a Boolean but found null: null"),
        ),
        (
            failed_assertions.as_str(),
            Some("Failed assertions:\n- alpha needs a disk\n- alpha needs a user"),
        ),
        (several, Some("alpha has no system yet")),
        (
            "error:\n       … while evaluating the attribute 'alpha'\n",
            None,
        ),
        (
            continued,
            Some("attribute 'web' missing\nat /srv/hive/flake.nix:12:5\ndid you mean 'www'?"),
        ),
        (FOOTER, None),
        ("error:\n", None),
        ("", None),
    ];

    for (output, expected) in cases {
        assert_eq!(error_summary(output).as_deref(), expected, "{output}");
    }
}

#[test]
fn without_an_error_line_the_tail_drops_the_footer_and_warnings() {
    let plain =
        format!("warning: Git tree '/srv/hive' is dirty\nalpha: hive.nix is missing\n{FOOTER}");

    assert_eq!(failure_summary(&plain), "alpha: hive.nix is missing");
    assert_eq!(failure_summary(FOOTER), "");
    assert_eq!(
        failure_summary("error: beta has no address yet\nERROR -----\n"),
        "beta has no address yet"
    );
}

#[test]
fn a_long_line_is_cut() {
    let long = format!("error: {}", "x".repeat(5000));

    assert_eq!(
        error_summary(&long).map(|text| text.chars().count()),
        Some(SUMMARY_CHARS)
    );
    assert_eq!(
        failure_summary(&"y".repeat(5000)).chars().count(),
        SUMMARY_CHARS
    );
}
