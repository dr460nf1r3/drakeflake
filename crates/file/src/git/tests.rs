use super::*;

fn ran(success: bool, stdout: &str, stderr: &str) -> Captured {
    Captured::new(
        Some(if success { 0 } else { 128 }),
        stdout.into(),
        stderr.to_owned(),
    )
}

#[test]
fn only_a_work_tree_goes_on_to_the_tracking_check() {
    let dubious = "fatal: detected dubious ownership in repository at '/etc/nixos'";

    for (probe, expected) in [
        (Ok(ran(true, "true\n", "")), None),
        (Ok(ran(true, "false\n", "")), Some(GitState::NotARepository)),
        (
            Ok(ran(false, "", "fatal: not a git repository")),
            Some(GitState::NotARepository),
        ),
        (Ok(ran(false, "", dubious)), Some(GitState::Refused)),
        // An unreadable repository must not be reported as absent, or a save would run git init inside it.
        (
            Ok(ran(false, "", "fatal: unable to read config file")),
            Some(GitState::Unknown),
        ),
        (
            Err(ExecError::Failed("git: not found".to_owned())),
            Some(GitState::Unknown),
        ),
    ] {
        assert_eq!(
            outside_work_tree(probe.as_ref(), Path::new("/etc/nixos")),
            expected,
            "{probe:?}"
        );
    }
}

#[test]
fn ls_files_decides_whether_the_file_is_tracked() {
    let tracked = |probe: Result<Captured, ExecError>| {
        tracking(
            probe.as_ref(),
            Path::new("/etc/nixos"),
            OsStr::new("drakeflake.nix"),
        )
    };

    assert_eq!(
        tracked(Ok(ran(true, "drakeflake.nix\n", ""))),
        GitState::Tracked
    );
    assert_eq!(
        tracked(Ok(ran(false, "", "error: pathspec did not match"))),
        GitState::Untracked
    );
    assert_eq!(
        tracked(Err(ExecError::Failed("timed out".to_owned()))),
        GitState::Unknown
    );
}

#[test]
fn git_gets_the_raw_file_name_after_a_separator() {
    use std::os::unix::ffi::OsStrExt as _;

    use drakeflake_exec::testing::{ScriptedRunner, success};

    let name = OsStr::from_bytes(b"-n\xff.nix");
    let managed = Path::new("/etc/nixos").join(name);
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success("true\n")),
        Ok(success("")),
        Ok(success("")),
    ]);

    assert_eq!(git_state(&exec, &managed), GitState::Tracked);
    git_track(&exec, &managed).unwrap();

    let calls = runner.calls();
    assert_eq!(calls.len(), 3);
    assert!(
        calls
            .iter()
            .all(|call| call.env == [("LC_ALL".into(), "C".into())]),
        "{calls:?}"
    );

    for call in &calls[1..] {
        assert_eq!(
            call.args.iter().rev().take(2).collect::<Vec<_>>(),
            [name, OsStr::new("--")]
        );
    }
}
