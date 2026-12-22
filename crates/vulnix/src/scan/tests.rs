use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const ONE: &str = r#"[{"pname": "zlib", "version": "1.3", "affected_by": ["CVE-2026-1"]}]"#;

fn scan_with(exec: &Context) -> Result<Report, VulnixError> {
    scan(
        exec,
        Path::new("/bin/vulnix"),
        "/nix/store/a-system".into(),
        Path::new("/cache/data"),
        7,
    )
}

#[test]
fn the_exit_code_for_findings_is_no_error() {
    let found = Captured::new(Some(2_i32), ONE.into(), String::new());
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(found), Ok(success("[]"))]);

    let report = scan_with(&exec).unwrap();

    assert_eq!(report.packages[0].name, "zlib");
    assert_eq!(report.scanned_at, 7);
    assert_eq!(scan_with(&exec).unwrap().packages, []);
    assert_eq!(
        runner.calls()[0].arg_after("--cache-dir"),
        Some("/cache/data")
    );
}

#[test]
fn a_crash_shows_the_last_line_of_the_traceback() {
    let crash = failure("Traceback (most recent call last):\n  File \"x\"\nProxyError: no route\n");
    let (_, exec) = ScriptedRunner::answering(vec![Ok(crash)]);

    assert_eq!(
        scan_with(&exec).unwrap_err().to_string(),
        "vulnix failed: ProxyError: no route"
    );
}
