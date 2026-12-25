use drakeflake_exec::testing::{ScriptedRunner, commit, run_git, success};

use super::*;

fn ran(success: bool, stdout: &str, stderr: &str) -> Captured {
    Captured::new(
        Some(if success { 0 } else { 128 }),
        stdout.into(),
        stderr.to_owned(),
    )
}

fn state(answers: Vec<Result<Captured, ExecError>>) -> FileState {
    let (_runner, exec) = ScriptedRunner::answering(answers);
    file_state(&exec, Path::new("/etc/nixos/drakeflake.nix"))
}

#[test]
fn only_a_work_tree_goes_on_to_the_tracking_check() {
    let dubious = "fatal: detected dubious ownership in repository at '/etc/nixos'";

    for (answer, expected) in [
        (Ok(ran(true, "true\n", "")), FileState::Tracked),
        (Ok(ran(true, "false\n", "")), FileState::NotARepository),
        (
            Ok(ran(false, "", "fatal: not a git repository")),
            FileState::NotARepository,
        ),
        (Ok(ran(false, "", dubious)), FileState::Refused),
        // An unreadable repository must not be reported as absent, or a save would run git init inside it.
        (
            Ok(ran(false, "", "fatal: unable to read config file")),
            FileState::Unknown,
        ),
        (
            Err(ExecError::Failed("git: not found".to_owned())),
            FileState::Unknown,
        ),
    ] {
        let shown = format!("{answer:?}");
        assert_eq!(
            state(vec![answer, Ok(ran(true, "drakeflake.nix\n", ""))]),
            expected,
            "{shown}"
        );
    }
}

#[test]
fn ls_files_decides_whether_the_file_is_tracked() {
    let inside = || Ok(ran(true, "true\n", ""));
    let unlisted = ran(false, "", "error: pathspec did not match");
    let late = Err(ExecError::Failed("timed out".to_owned()));

    assert_eq!(state(vec![inside(), Ok(unlisted)]), FileState::Untracked);
    assert_eq!(state(vec![inside(), late]), FileState::Unknown);
}

#[test]
fn git_gets_the_raw_file_name_after_a_separator() {
    let name = OsStr::from_bytes(b"-n\xff.nix");
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success("true\n")), Ok(success(""))]);

    let file = Path::new("/etc/nixos").join(name);
    assert_eq!(file_state(&exec, &file), FileState::Tracked);

    let calls = runner.calls();
    assert_eq!(calls.len(), 2);

    for call in &calls {
        assert!(call.env.contains(&("LC_ALL".into(), "C".into())));
        assert!(
            call.env
                .contains(&("GIT_OPTIONAL_LOCKS".into(), "0".into()))
        );
    }

    assert_eq!(
        calls[1].args.iter().rev().take(2).collect::<Vec<_>>(),
        [name, OsStr::new("--")]
    );
}

#[test]
fn files_and_changes_of_a_repository() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let context = Context::system();
    let repository = Repository::at(&context, path);
    let list = |files: Option<Vec<PathBuf>>| {
        let mut files = files.unwrap();
        files.sort();
        files
    };

    assert!(repository.tracked_files().is_none());
    assert_eq!(repository.has_tracked_changes(), None);

    run_git(path, &["init", "-q"]);
    std::fs::write(path.join(".gitignore"), "ignored.nix\n").unwrap();
    commit(path, "[a].nix", "first");
    std::fs::write(path.join("ignored.nix"), "").unwrap();
    std::fs::write(path.join("a.nix"), "").unwrap();

    assert_eq!(
        list(repository.tracked_files()),
        [Path::new(".gitignore"), Path::new("[a].nix")]
    );
    assert_eq!(
        list(repository.unignored_files(Some("nix"))),
        [Path::new("[a].nix"), Path::new("a.nix")]
    );
    assert_eq!(
        file_state(&context, &path.join("a.nix")),
        FileState::Untracked
    );
    assert_eq!(repository.has_tracked_changes(), Some(false));
    assert_eq!(repository.tracked_changes().as_deref(), Some(""));

    std::fs::write(path.join("[a].nix"), "second").unwrap();
    assert_eq!(repository.has_tracked_changes(), Some(true));
    assert!(repository.tracked_changes().unwrap().contains("+second"));
    assert_eq!(
        repository.committed_text(OsStr::new("[a].nix")).as_deref(),
        Some("first")
    );
}

#[test]
fn an_empty_setting_counts_as_none() {
    let dir = tempfile::tempdir().unwrap();
    let context = Context::system();
    let repository = Repository::at(&context, dir.path());
    run_git(dir.path(), &["init", "-q"]);
    run_git(dir.path(), &["config", "user.name", ""]);
    run_git(dir.path(), &["config", "branch.main.remote", "origin"]);

    assert_eq!(repository.setting("user.name"), None);
    assert_eq!(repository.remote_of("main").as_deref(), Some("origin"));
}
