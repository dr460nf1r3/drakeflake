use drakeflake_exec::Context;
use drakeflake_exec::testing::{clone_in, commit, failure, run_git};

use super::*;
use crate::hub::fleet::Reload;
use crate::hub::test_support::{
    console_lines, hub_with, local_target, reloading_hub, system_until_finished, wait_until_idle,
};

fn fetched(flake: &Path) -> Exclusive {
    let run = Exclusive::detached(&hub_with(Some(local_target(flake))));
    assert_eq!(reason(run.fetch_upstream(flake)), "done");
    run
}

fn reason(result: Result<(), Stop>) -> String {
    match result {
        Err(Stop::Because(reason)) => reason,
        Err(Stop::Cancelled) => "cancelled".to_owned(),
        Ok(()) => "done".to_owned(),
    }
}

fn was_pulled(hub: &Hub) -> bool {
    let messages = hub.mail.generations.take();

    messages
        .iter()
        .any(|message| matches!(message, GenerationsMsg::Git(SyncMsg::Pulled)))
}

fn text(file: PathBuf) -> String {
    std::fs::read_to_string(file).unwrap()
}

#[test]
fn a_fetch_lists_the_new_commits_and_a_pull_brings_them() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    commit(&theirs, "nix/flake.nix", "second");
    commit(&theirs, "nix/more.nix", "third");
    std::fs::write(flake.join("drakeflake.nix"), "{ }").unwrap();
    run_git(&flake, &["add", "-N", "drakeflake.nix"]);

    let run = fetched(&flake);
    let new = Repository::at(&Context::system(), &flake)
        .commits(Commits::Incoming)
        .unwrap();

    let subjects: Vec<&str> = new.iter().map(|commit| commit.subject.as_str()).collect();

    assert_eq!(subjects, ["third", "second"]);
    assert_eq!(text(flake.join("flake.nix")), "first");
    assert!(!was_pulled(run.hub()));

    assert_eq!(reason(run.fast_forward(&flake)), "done");
    assert_eq!(text(flake.join("flake.nix")), "second");
    assert_eq!(text(flake.join("drakeflake.nix")), "{ }");
    assert!(was_pulled(run.hub()));

    let merge = "git merge --ff-only --no-autostash --no-overwrite-ignore";
    let lines = console_lines(run.hub());
    assert!(lines.iter().any(|line| line.contains(merge)), "{lines:?}");

    assert_eq!(reason(run.fast_forward(&flake)), "done");
    assert!(!was_pulled(run.hub()), "nothing was left to pull");
}

#[test]
fn a_change_in_the_way_is_named_and_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    commit(&theirs, "nix/flake.nix", "second");
    run_git(&flake, &["config", "merge.autoStash", "true"]);

    for file in ["flake.nix", "notes"] {
        std::fs::write(flake.join(file), "mine").unwrap();
    }

    let run = fetched(&flake);

    assert_eq!(
        reason(run.fast_forward(&flake)),
        "Git did not pull, because the new commits change files with uncommitted changes: nix/flake.nix. Commit or undo these changes first."
    );
    assert_eq!(text(flake.join("flake.nix")), "mine");
    assert!(!was_pulled(run.hub()));
}

#[test]
fn an_ignored_file_is_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    commit(&theirs, "nix/local.nix", "theirs");

    for (file, text) in [
        ("../.git/info/exclude", "local.nix\n"),
        ("local.nix", "mine"),
    ] {
        std::fs::write(flake.join(file), text).unwrap();
    }

    assert_eq!(
        reason(fetched(&flake).fast_forward(&flake)),
        "Git did not pull. The Console shows why."
    );
    assert_eq!(text(flake.join("local.nix")), "mine");
}

#[test]
fn diverged_branches_are_left_to_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    commit(&theirs, "nix/flake.nix", "theirs");
    commit(&flake, "mine.nix", "mine");

    assert_eq!(
        reason(fetched(&flake).fast_forward(&flake)),
        "main and origin/main have diverged. Merge or rebase in a terminal."
    );
    assert_eq!(text(flake.join("flake.nix")), "first");
}

#[test]
fn without_an_upstream_nothing_is_fetched() {
    let dir = tempfile::tempdir().unwrap();
    let (_, flake) = clone_in(dir.path());
    let run = Exclusive::detached(&hub_with(None));

    run_git(&flake, &["switch", "-q", "-c", "local"]);
    assert_eq!(
        reason(run.fetch_upstream(&flake)),
        "local follows no remote branch."
    );

    run_git(&flake, &["switch", "-q", "--detach"]);
    assert_eq!(
        reason(run.fast_forward(&flake)),
        "No branch is checked out."
    );

    assert_eq!(
        reason(run.fetch_upstream(dir.path())),
        "The folder is in no git repository."
    );
}

#[test]
fn a_failed_fetch_says_which_remote() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    std::fs::remove_dir_all(theirs).unwrap();
    let hub = hub_with(Some(local_target(&flake)));

    fetch(&hub).unwrap();
    system_until_finished(&hub);

    let told = hub.mail.generations.take().into_iter().any(|message| {
        matches!(
            message,
            GenerationsMsg::Git(SyncMsg::Stopped(reason))
                if reason == "Fetching origin failed. The Console shows what git said."
        )
    });

    assert!(told);
}

#[test]
fn a_flake_that_is_not_local_has_nothing_to_fetch() {
    let hub = hub_with(None);

    assert!(matches!(fetch(&hub), Err(HubError::NoLocalFlake)));
    assert!(matches!(pull(&hub), Err(HubError::NoLocalFlake)));
}

#[test]
fn a_refusal_names_only_some_files() {
    let files: Vec<String> = (1..=7_u8).map(|number| format!("{number}.nix")).collect();

    assert!(refusal(&files).contains("changes: 1.nix, 2.nix, 3.nix, 4.nix, 5.nix and 2 more."));
}

#[test]
fn the_branch_of_a_flake_that_was_left_is_not_shown() {
    for (reload, answers) in [(Reload::SameFlake, 1), (Reload::OtherFlake, 0)] {
        let target = local_target(Path::new("/flake"));
        let hub = reloading_hub(target, reload, |_| Ok(failure("fatal: no")));

        load(&hub);
        wait_until_idle(&hub);

        assert_eq!(hub.mail.generations.take().len(), answers, "{reload:?}");
    }
}
