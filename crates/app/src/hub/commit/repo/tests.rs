use super::super::message::{COMMIT_SUBJECT, commit_body};
use super::*;
use crate::hub::test_support::bool_state;

const LOCK: &str = r#"{
    "nodes": {
        "nixpkgs": {"locked": {"rev": "aaaaaaaabbbb"}},
        "root": {"inputs": {"nixpkgs": "nixpkgs"}}
    },
    "root": "root",
    "version": 7
}"#;

fn git(dir: &Path, args: &[&str]) -> String {
    let dir = dir.to_string_lossy();
    let mut full = vec!["-C", &dir];
    full.extend(args);
    let captured = Context::system()
        .command("git", &full, GIT_TIMEOUT)
        .unwrap();

    assert!(captured.success(), "{args:?}: {}", captured.stderr());
    captured.into_stdout()
}

fn repo_with_lock() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.email", "test@example.com"]);
    git(path, &["config", "user.name", "Test"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::write(path.join("drakeflake.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("flake.lock"), LOCK).unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "start"]);
    dir
}

#[test]
fn staging_and_committing_round_trip() {
    let dir = repo_with_lock();
    let path = dir.path();
    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();

    let staged = stage_all(&Context::system(), path).unwrap();

    assert_eq!(staged, vec![arg("drakeflake.nix")]);

    let before = bool_state(&[("a.old", "true")]);
    let after = bool_state(&[("a.old", "true"), ("a.new", "true")]);
    let old_lock = head_lock(&Context::system(), path).unwrap();
    let mut body = commit_body(
        Some(&before),
        &after,
        Some(&old_lock),
        worktree_lock(path).as_deref(),
        drakeflake_file::ModuleKind::System,
    );

    if body.is_empty() {
        body = staged
            .iter()
            .map(|file| format!("- {} updated", file.to_string_lossy()))
            .collect::<Vec<_>>()
            .join("\n");
    }

    let commit =
        commit_staged(&Context::system(), path, COMMIT_SUBJECT, &body, &[arg(".")]).unwrap();

    assert_eq!(
        git(path, &["rev-parse", "HEAD"]).get(..7),
        Some(commit.as_str())
    );

    let log = git(path, &["log", "-1", "--format=%s%n%b"]);

    assert_eq!(log, "drakeflake: update config\n- a.new added\n\n");
}

#[test]
fn clean_checkout_stages_nothing() {
    let dir = repo_with_lock();

    assert_eq!(
        stage_all(&Context::system(), dir.path()).unwrap(),
        Vec::<OsString>::new()
    );
}

#[test]
#[cfg_attr(target_os = "macos", ignore = "APFS refuses such a name")]
fn a_file_name_that_is_not_utf8_is_staged_and_committed() {
    let dir = repo_with_lock();
    let path = dir.path();
    let name = OsString::from_vec(b"caf\xe9.nix".to_vec());
    std::fs::write(path.join(&name), "{ }\n").unwrap();

    let staged = stage_all(&Context::system(), path).unwrap();

    assert_eq!(staged, vec![name]);
    commit_staged(&Context::system(), path, COMMIT_SUBJECT, "", &staged).unwrap();
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

#[test]
fn committed_lock_is_read_back() {
    let dir = repo_with_lock();
    let locked = head_lock(&Context::system(), dir.path()).unwrap();

    assert_eq!(locked.len(), 1);
    assert_eq!(locked[0].name, "nixpkgs");
}

#[test]
fn a_broken_worktree_lock_is_unknown_not_empty() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("flake.lock"), "not json").unwrap();

    assert_eq!(worktree_lock(dir.path()), None);
}

#[test]
fn a_folder_without_repository_gets_one_and_its_first_commit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    std::fs::write(path.join("flake.nix"), "{ outputs = _: { }; }\n").unwrap();

    assert_eq!(
        ensure_repository(&Context::system(), path).unwrap(),
        Repository::Created
    );
    assert_eq!(
        ensure_repository(&Context::system(), path).unwrap(),
        Repository::Existing,
        "created twice"
    );

    git(path, &["config", "user.email", "test@example.com"]);
    git(path, &["config", "user.name", "Test"]);
    git(path, &["config", "commit.gpgsign", "false"]);

    assert_eq!(
        stage_all(&Context::system(), path).unwrap(),
        vec![arg("flake.nix")]
    );
    assert_eq!(head_lock(&Context::system(), path), None);

    commit_staged(
        &Context::system(),
        path,
        COMMIT_SUBJECT,
        "- flake.nix updated",
        &[arg(".")],
    )
    .unwrap();

    assert_eq!(
        git(path, &["log", "--format=%s"]),
        "drakeflake: update config\n"
    );
}

#[test]
fn only_the_flake_folder_is_staged_and_committed() {
    let dir = repo_with_lock();
    let path = dir.path();
    let flake = path.join("nixos");
    std::fs::create_dir_all(&flake).unwrap();
    std::fs::write(flake.join("flake.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();
    std::fs::write(path.join("notes.txt"), "mine\n").unwrap();
    git(path, &["add", "notes.txt"]);

    assert_eq!(
        ensure_repository(&Context::system(), &flake).unwrap(),
        Repository::Existing
    );
    assert_eq!(
        stage_all(&Context::system(), &flake).unwrap(),
        vec![arg("flake.nix")]
    );

    commit_staged(
        &Context::system(),
        &flake,
        COMMIT_SUBJECT,
        "- flake.nix updated",
        &[arg(".")],
    )
    .unwrap();

    assert_eq!(
        git(path, &["show", "--name-only", "--format="]),
        "nixos/flake.nix\n"
    );

    assert_eq!(
        git(path, &["status", "--porcelain"]),
        " M drakeflake.nix\nA  notes.txt\n"
    );
}

#[test]
fn the_committed_lock_of_a_flake_folder_is_found() {
    let dir = repo_with_lock();
    let path = dir.path();
    let flake = path.join("nixos");
    std::fs::create_dir_all(&flake).unwrap();
    std::fs::write(flake.join("flake.lock"), LOCK).unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "nested"]);

    assert_eq!(
        head_lock(&Context::system(), &flake).map(|lock| lock.len()),
        Some(1)
    );
}

#[test]
fn only_missing_identity_parts_fall_back() {
    assert_eq!(
        fallback_identity(true, true, Some("box")),
        Vec::<String>::new()
    );
    assert_eq!(
        fallback_identity(false, true, Some("box")),
        vec!["-c", "user.name=DrakeFlake"]
    );
    assert_eq!(
        fallback_identity(true, false, Some("box")),
        vec!["-c", "user.email=drakeflake@box"]
    );

    assert_eq!(
        fallback_identity(true, false, Some("")),
        vec!["-c", "user.email=drakeflake@localhost"]
    );
}

#[test]
fn a_repository_without_identity_commits_as_drakeflake() {
    let dir = repo_with_lock();
    let path = dir.path();

    git(path, &["config", "user.name", ""]);
    git(path, &["config", "user.email", ""]);
    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();
    stage_all(&Context::system(), path).unwrap();

    commit_staged(
        &Context::system(),
        path,
        COMMIT_SUBJECT,
        "- drakeflake.nix updated",
        &[arg(".")],
    )
    .unwrap();

    let author = git(path, &["log", "-1", "--format=%an <%ae>"]);

    assert!(author.starts_with("DrakeFlake <drakeflake@"), "{author}");
}

#[test]
#[ignore = "needs DRAKEFLAKE_TEST_FLAKE and git"]
fn vm_git_roundtrip() {
    let source = std::env::var("DRAKEFLAKE_TEST_FLAKE").expect("set DRAKEFLAKE_TEST_FLAKE");

    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("flake");

    for (program, args) in [("cp", ["-r", &source]), ("chmod", ["-R", "u+w"])] {
        let status = std::process::Command::new(program)
            .args(args)
            .arg(&dir)
            .status()
            .unwrap();

        assert!(status.success(), "{program} the fixture copy failed");
    }

    assert_eq!(
        ensure_repository(&Context::system(), &dir).unwrap(),
        Repository::Created,
        "no repository created"
    );
    assert_eq!(
        ensure_repository(&Context::system(), &dir).unwrap(),
        Repository::Existing,
        "existing repository remade"
    );

    std::fs::write(dir.join("drakeflake-test.txt"), "-owned\n").unwrap();
    let staged = stage_all(&Context::system(), &dir).unwrap();
    assert!(
        staged.iter().any(|path| path == "drakeflake-test.txt"),
        "{staged:?}"
    );

    let commit = commit_staged(
        &Context::system(),
        &dir,
        "integration test",
        "vm_git_roundtrip",
        &[arg(".")],
    )
    .unwrap();

    assert_eq!(
        git(&dir, &["rev-parse", "HEAD"]).get(..7),
        Some(commit.as_str())
    );

    let locked = head_lock(&Context::system(), &dir).expect("no lock at HEAD after the commit");

    assert!(
        locked.iter().any(|input| input.name == "nixpkgs"),
        "{locked:?}"
    );
}

#[test]
fn only_the_written_files_are_staged_and_committed() {
    let dir = repo_with_lock();
    let path = dir.path();
    let parts = path.join("drakeflake");
    std::fs::create_dir_all(&parts).unwrap();
    std::fs::write(parts.join("old*.nix"), "{ }\n").unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "parts"]);

    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();
    std::fs::write(parts.join("new.nix"), "{ b = 1; }\n").unwrap();
    std::fs::remove_file(parts.join("old*.nix")).unwrap();
    std::fs::write(path.join("flake.lock"), "{}\n").unwrap();
    std::fs::write(path.join("half-done.nix"), "{ c = \n").unwrap();

    let staged = stage_files(
        &Context::system(),
        path,
        &[&path.join("drakeflake.nix"), &parts.join("new.nix")],
        &[parts.join("old*.nix"), parts.join("never-tracked.nix")],
    )
    .unwrap();

    assert_eq!(
        staged,
        vec![
            arg("drakeflake.nix"),
            arg("drakeflake/new.nix"),
            arg("drakeflake/old*.nix")
        ]
    );

    commit_staged(
        &Context::system(),
        path,
        COMMIT_SUBJECT,
        "- update",
        &staged,
    )
    .unwrap();

    assert_eq!(
        git(path, &["status", "--porcelain"]),
        " M flake.lock\n?? half-done.nix\n",
        "the user's own work stays out of the commit"
    );
    assert_eq!(
        stage_files(&Context::system(), path, &[Path::new("/etc/hosts")], &[]).unwrap(),
        Vec::<OsString>::new(),
        "a file outside the flake is skipped"
    );
}

#[test]
fn a_git_failure_without_stderr_still_says_something() {
    let quiet = GitError::failed(&Captured::new(Some(128_i32), Vec::new(), " \n".to_owned()));
    assert_eq!(quiet.to_string(), "git exited with code 128");

    let killed = GitError::failed(&Captured::new(None, Vec::new(), String::new()));
    assert_eq!(killed.to_string(), "git was stopped by a signal");

    let loud = GitError::failed(&Captured::new(
        Some(1_i32),
        Vec::new(),
        "fatal: no\n".to_owned(),
    ));

    assert_eq!(loud.to_string(), "git exited with code 1: fatal: no");
}
