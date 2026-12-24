use drakeflake_exec::ExecError;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const MERGE: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";
const TIP: &str = "23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";

fn commit(text: &str) -> Commit {
    text.parse().unwrap()
}

fn pull_body(state: &str, merged: bool, title: &str) -> String {
    serde_json::json!({
        "number": 605_218,
        "title": title,
        "state": state,
        "merged": merged,
        "merge_commit_sha": MERGE,
        "base": {"ref": "master", "repo": {"default_branch": "master"}},
    })
    .to_string()
}

fn pull_from(body: &str, trailer: &str) -> Result<Pull, GithubError> {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(&format!("{body}\n{trailer}")))]);

    Github::new(&exec, &Login::anonymous()).pull(&Repo::nixpkgs(), 605_218)
}

#[test]
fn a_pull_request_is_open_closed_or_merged() {
    let state = |state: &str, merged| {
        pull_from(&pull_body(state, merged, "t"), "200 59 1")
            .unwrap()
            .state
    };

    assert_eq!(state("open", false), PullState::Open);
    assert_eq!(state("closed", false), PullState::Closed);
    assert_eq!(state("closed", true), PullState::Merged(commit(MERGE)));
}

#[test]
fn a_title_loses_hidden_characters_and_its_tail() {
    let title = format!("fix\u{202e}\n: {}", "x".repeat(500));
    let pull = pull_from(&pull_body("open", false, &title), "200 59 1").unwrap();

    assert!(pull.title.starts_with("fix: xxx"));
    assert_eq!(pull.title.chars().count(), MAX_TITLE);
}

#[test]
fn the_status_line_names_the_problem() {
    let error = |trailer: &str| pull_from("{}", trailer).unwrap_err();

    assert!(matches!(
        error("403 0 1797958500"),
        GithubError::LimitReached(Some(1_797_958_500))
    ));
    assert!(matches!(error("429  "), GithubError::LimitReached(None)));
    assert!(matches!(error("403 12 1"), GithubError::Status(403)));
    assert!(matches!(error("403 12 1 "), GithubError::Status(403)));
    assert!(matches!(
        error("403 12 1 60"),
        GithubError::LimitReached(None)
    ));
    assert!(matches!(error("404 12 1"), GithubError::NotFound));
    assert!(matches!(error("301 12 1"), GithubError::Moved));
    assert!(matches!(error("200 12 1"), GithubError::BadAnswer(_)));
    assert!(matches!(error("nonsense"), GithubError::BadAnswer(_)));
}

#[test]
fn a_revision_contains_a_commit_that_is_behind_it() {
    let contains = |status: &str| {
        let body = format!("{{\"status\":\"{status}\"}}\n200 59 1");
        let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&body))]);
        let found = Github::new(&exec, &Login::anonymous()).contains(
            &Repo::nixpkgs(),
            &commit(TIP),
            &commit(MERGE),
        );

        let url = format!(
            "https://api.github.com/repos/NixOS/nixpkgs/compare/{TIP}...{MERGE}?per_page=1&page=2"
        );

        assert!(runner.calls()[0].has_arg(&url));
        found
    };

    assert!(contains("behind").unwrap());
    assert!(contains("identical").unwrap());
    assert!(!contains("ahead").unwrap());
    assert!(!contains("diverged").unwrap());
    assert!(matches!(contains("odd"), Err(GithubError::BadAnswer(_))));
}

#[test]
fn curl_reads_no_config_file_and_only_uses_https() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(failure(
        "curl: (6) Could not resolve host: api.github.com\n",
    ))]);

    let error = Github::new(&exec, &Login::anonymous())
        .pull(&Repo::nixpkgs(), 1)
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "GitHub cannot be reached: curl: (6) Could not resolve host: api.github.com"
    );

    let call = &runner.calls()[0];

    assert_eq!(call.args[0], "-q");
    assert_eq!(call.arg_after("--proto"), Some("=https"));
    assert!(!call.has_arg("-L"));
}

#[test]
fn the_tips_skip_a_branch_with_an_unusable_name() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&format!(
        "{TIP}\trefs/heads/nixos-unstable\nshort\trefs/heads/master\n"
    )))]);

    let branches = ["nixos-unstable", "--upload-pack=x", "master"].map(str::to_owned);
    let tips = Github::new(&exec, &Login::anonymous())
        .tips(&Repo::nixpkgs(), &branches.into())
        .unwrap();

    assert_eq!(
        tips,
        BTreeMap::from([("nixos-unstable".to_owned(), commit(TIP))])
    );
    assert_eq!(runner.calls()[0].args.len(), 5);
}

#[test]
fn a_cancelled_request_is_told_apart() {
    let (_, exec) = ScriptedRunner::answering(vec![Err(ExecError::Cancelled(None))]);

    assert!(
        Github::new(&exec, &Login::anonymous())
            .pull(&Repo::nixpkgs(), 1)
            .unwrap_err()
            .is_cancelled()
    );
}

#[test]
fn the_head_of_a_pull_request_needs_no_counted_call() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(&format!("{TIP}\trefs/pull/605218/head\n"))),
        Ok(success("")),
    ]);

    let login = Login::anonymous();
    let github = Github::new(&exec, &login);

    assert_eq!(github.head(&Repo::nixpkgs(), 605_218).unwrap(), commit(TIP));
    assert!(matches!(
        github.head(&Repo::nixpkgs(), 1),
        Err(GithubError::NotFound)
    ));
    assert!(runner.calls()[0].has_arg("refs/pull/605218/head"));
}

#[test]
fn the_changed_files_are_read_from_one_page() {
    let body = r#"[{"filename":"pkgs/by-name/he/hello/package.nix","status":"modified"}]"#;
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&format!("{body}\n200 59 1")))]);

    assert_eq!(
        Github::new(&exec, &Login::anonymous())
            .changed_files(&Repo::nixpkgs(), 7)
            .unwrap(),
        ["pkgs/by-name/he/hello/package.nix"]
    );
    assert!(
        runner.calls()[0]
            .has_arg("https://api.github.com/repos/NixOS/nixpkgs/pulls/7/files?per_page=100")
    );
}

#[test]
fn a_comparison_with_a_lost_commit_does_not_blame_the_pull_request() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success("{}\n404 59 1 "))]);

    let error = Github::new(&exec, &Login::anonymous())
        .contains(&Repo::nixpkgs(), &commit(TIP), &commit(MERGE))
        .unwrap_err();

    assert!(matches!(error, GithubError::CommitsGone));
}
