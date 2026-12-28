use std::process::Command;
use std::sync::Arc;

use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_exec::{Context, LONG_TIMEOUT};

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::hub_with;

const HARDWARE: &str = "facter.json";

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    for (key, value) in [
        ("user.email", "t@example.com"),
        ("user.name", "T"),
        ("commit.gpgsign", "false"),
    ] {
        git(path, &["config", key, value]);
    }

    std::fs::write(path.join("drakeflake.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("flake.lock"), "{}\n").unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "start"]);
    dir
}

fn apply(path: &Path, lock_before: &str) -> String {
    apply_in(&Arc::new(Hub::default()), path, lock_before)
}

fn apply_in(hub: &Arc<Hub>, path: &Path, lock_before: &str) -> String {
    let run = Exclusive::detached(hub);
    let prepared = Prepared {
        dir: Some(path.to_path_buf()),
        created_repository: false,
        lock: Some(lock_before.as_bytes().to_vec()),
    };

    let mut written = WritePlan {
        entry: path.join("drakeflake.nix"),
        ..WritePlan::default()
    };

    written
        .write
        .insert(path.join("drakeflake.nix"), String::new());

    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();
    commit_applied(&run, &prepared, &written, None, &ManagedState::default());
    git(path, &["status", "--porcelain"])
}

#[test]
fn the_lock_is_committed_only_when_the_operation_changed_it() {
    let dir = repository();
    let path = dir.path();
    std::fs::write(path.join("flake.lock"), "{ \"mine\": 1 }\n").unwrap();
    std::fs::write(path.join("half-done.nix"), "{ c = \n").unwrap();

    assert_eq!(
        apply(path, "{ \"mine\": 1 }\n"),
        " M flake.lock\n?? half-done.nix\n",
        "the user's own lock edit stays out"
    );

    assert_eq!(
        apply(path, "{}\n"),
        "?? half-done.nix\n",
        "the rebuild wrote the lock"
    );
}

#[test]
fn a_file_added_to_git_in_the_app_is_committed_with_the_settings() {
    let dir = repository();
    let path = dir.path();
    let hub = Arc::new(Hub::default());
    let secret = path.join("secrets/mail.yaml");
    std::fs::create_dir_all(path.join("secrets")).unwrap();
    std::fs::write(&secret, "password: ENC\n").unwrap();
    git(path, &["add", "--intent-to-add", "secrets/mail.yaml"]);
    hub.pending_files().add_new(&secret);

    // sops may write the file again before the settings are applied.
    std::fs::write(&secret, "password: ENC2\n").unwrap();

    assert_eq!(apply_in(&hub, path, "{}\n"), "");
    assert_eq!(
        git(path, &["show", "HEAD:secrets/mail.yaml"]),
        "password: ENC2\n"
    );

    std::fs::write(&secret, "password: ENC3\n").unwrap();
    std::fs::write(path.join("drakeflake.nix"), "{ }\n").unwrap();
    assert_eq!(apply_in(&hub, path, "{}\n"), " M secrets/mail.yaml\n");
}

#[test]
fn a_file_added_before_a_restart_is_committed_unless_it_left_git() {
    let dir = repository();
    let path = dir.path();
    let hub = Arc::new(Hub::default());

    for name in ["mail.yaml", "web.yaml"] {
        std::fs::write(path.join(name), "password: ENC\n").unwrap();
        git(path, &["add", "--intent-to-add", name]);
        PendingFiles::for_hub(hub.caches()).add_new(&path.join(name));
    }

    git(path, &["rm", "-q", "--cached", "web.yaml"]);

    assert_eq!(apply_in(&hub, path, "{}\n"), "?? web.yaml\n");
    assert_eq!(git(path, &["show", "HEAD:mail.yaml"]), "password: ENC\n");
}

/// Commits `facter.json` as after an install, in a repository where `known` ran first.
fn wrote_hardware(known: impl FnOnce(&Path), auto_commit: bool) -> (FileInGit, String) {
    let dir = repository();
    let path = dir.path();
    let file = path.join(HARDWARE);
    std::fs::write(&file, "{ }\n").unwrap();
    known(path);

    let run = Exclusive::detached(&Arc::new(Hub::default()));
    run.session().set_auto_commit(auto_commit);
    let found = commit_written(&run, path, &file, "- facter.json");

    (found, git(path, &["status", "--porcelain"]))
}

#[test]
fn a_new_file_is_committed_or_named_as_unknown() {
    assert_eq!(
        wrote_hardware(|_| {}, true),
        (FileInGit::Committed, String::new())
    );
    assert_eq!(
        wrote_hardware(|_| {}, false),
        (FileInGit::Unknown, "?? facter.json\n".to_owned())
    );
}

/// The flake sees a file that git tracks, so nothing is left for the user to do.
#[test]
fn a_file_git_already_knows_needs_no_add() {
    let commit = |path: &Path| {
        git(path, &["add", HARDWARE]);
        git(path, &["commit", "-qm", "hardware"]);
    };

    let commit_then_change = |path: &Path| {
        commit(path);
        std::fs::write(path.join(HARDWARE), "{ \"new\": 1 }\n").unwrap();
    };

    assert_eq!(
        wrote_hardware(commit, true),
        (FileInGit::Known, String::new())
    );
    assert_eq!(
        wrote_hardware(commit_then_change, false),
        (FileInGit::Known, " M facter.json\n".to_owned())
    );
}

#[test]
fn an_updated_lock_is_committed_alone() {
    let dir = repository();
    let path = dir.path();
    std::fs::write(path.join("flake.lock"), "{ }\n").unwrap();
    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();

    let run = Exclusive::detached(&Arc::new(Hub::default()));
    run.session().set_auto_commit(true);

    assert_eq!(commit_lock(&run, path), CommitResult::Committed);
    assert_eq!(git(path, &["status", "--porcelain"]), " M drakeflake.nix\n");
    assert_eq!(commit_lock(&run, path), CommitResult::Unchanged);
}

#[test]
fn a_lock_that_is_not_committed_has_a_reason() {
    let dir = repository();
    let path = dir.path();
    let run = Exclusive::detached(&Arc::new(Hub::default()));
    std::fs::write(path.join("flake.lock"), "{ }\n").unwrap();

    run.session().set_auto_commit(false);
    assert_eq!(commit_lock(&run, path), CommitResult::Off);

    run.session().set_auto_commit(true);
    std::fs::write(path.join(".git/index.lock"), "").unwrap();
    assert_eq!(commit_lock(&run, path), CommitResult::Failed);

    let plain = tempfile::tempdir().unwrap();
    assert_eq!(commit_lock(&run, plain.path()), CommitResult::NoRepository);
}

fn generated(files: &str) -> String {
    format!(
        "{}# drakeflake-files: {files}\n{{ }}\n",
        drakeflake_plan::HEADER
    )
}

fn commit_plan(path: &Path, entry: &str) -> String {
    let run = Exclusive::detached(&hub_with(None));
    let prepared = Prepared {
        dir: Some(path.to_path_buf()),
        created_repository: false,
        lock: read_lock_bytes(&path.join("flake.lock")),
    };

    let entry = path.join(entry);
    let written = WritePlan {
        entry: entry.clone(),
        write: [(entry, String::new())].into(),
        ..WritePlan::default()
    };

    commit_applied(&run, &prepared, &written, None, &ManagedState::default());
    git(path, &["status", "--porcelain"])
}

/// The save that removed the part ended in a failed rebuild, so this save knows nothing of it.
#[test]
fn a_part_removed_before_a_failed_rebuild_is_committed_later() {
    let dir = repository();
    let path = dir.path();
    let entry = path.join("drakeflake.nix");
    std::fs::create_dir_all(path.join("drakeflake")).unwrap();
    std::fs::write(path.join("drakeflake/old.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("drakeflake/kept.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("mine.nix"), "{ }\n").unwrap();
    std::fs::write(
        &entry,
        generated("[\"drakeflake/old.nix\",\"drakeflake/kept.nix\"]"),
    )
    .unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "parts"]);

    std::fs::remove_file(path.join("drakeflake/old.nix")).unwrap();
    std::fs::remove_file(path.join("mine.nix")).unwrap();
    std::fs::write(&entry, generated("[\"drakeflake/kept.nix\"]")).unwrap();

    assert_eq!(
        commit_plan(path, "drakeflake.nix"),
        " D mine.nix\n",
        "only the files of the app are committed"
    );
}

#[test]
fn an_entry_replaced_before_a_failed_rebuild_is_committed_later() {
    let dir = repository();
    let path = dir.path();
    std::fs::write(path.join("drakeflake.nix"), generated("[\"old.nix\"]")).unwrap();
    std::fs::write(path.join("old.nix"), "{ }\n").unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "single"]);

    std::fs::remove_file(path.join("drakeflake.nix")).unwrap();
    std::fs::remove_file(path.join("old.nix")).unwrap();
    std::fs::write(path.join("default.nix"), generated("[]")).unwrap();

    assert_eq!(commit_plan(path, "default.nix"), "");
}

#[test]
fn a_part_that_moves_leaves_no_copy_at_its_old_place() {
    let dir = repository();
    let path = dir.path();
    let context = Context::system();
    let text = "{ services.alpha.enable = true; services.alpha.ports = [ 1 2 3 ]; }\n".repeat(20);
    let (old, new) = (path.join("services.nix"), path.join("alpha.nix"));
    std::fs::write(&old, &text).unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "parts"]);
    std::fs::rename(&old, &new).unwrap();

    let staged = stage_files(&context, path, &[&new], &[old]).unwrap();
    commit_staged(&context, path, COMMIT_SUBJECT, "", &staged).unwrap();

    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

#[test]
fn a_commit_may_take_as_long_as_a_build() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("[main 1] done\n")));
    commit_staged(
        &exec,
        Path::new("/f"),
        COMMIT_SUBJECT,
        "",
        &[OsString::from(".")],
    )
    .unwrap();

    let calls = runner.calls();
    let commit = calls.iter().find(|call| call.has_arg("commit")).unwrap();
    assert_eq!(commit.timeout, LONG_TIMEOUT);
}

/// The password for the rebuild was refused, and a later rebuild without new changes worked.
#[test]
fn files_saved_before_a_failed_rebuild_are_committed_by_the_next_one() {
    let dir = repository();
    let path = dir.path();
    let entry = path.join("drakeflake.nix");
    std::fs::create_dir_all(path.join("drakeflake")).unwrap();
    std::fs::write(path.join("drakeflake/new.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("mine.nix"), "{ }\n").unwrap();
    let saved = |packages: &str, parts: &str| {
        let state = format!("# drakeflake-state: {{\"options\":{{}},\"packages\":[{packages}]}}");
        generated(parts).replace("{ }\n", &format!("{state}\n{{ }}\n"))
    };

    std::fs::write(&entry, saved("", "[]")).unwrap();
    git(path, &["commit", "-qam", "empty"]);
    std::fs::write(&entry, saved("\"jq\"", "[\"drakeflake/new.nix\"]")).unwrap();
    git(path, &["add", "--intent-to-add", "drakeflake/new.nix"]);

    let run = Exclusive::detached(&hub_with(None));
    saved::commit_entry(&run, path, &entry);
    assert_eq!(git(path, &["status", "--porcelain"]), "?? mine.nix\n");
    let message = git(path, &["show", "-s", "--format=%B"]);
    assert!(message.contains("ackages added"), "{message}");

    let commits = git(path, &["rev-list", "--count", "HEAD"]);
    saved::commit_entry(&run, path, &entry);
    assert_eq!(git(path, &["rev-list", "--count", "HEAD"]), commits);
}
