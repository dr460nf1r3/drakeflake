use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::error::GithubError;
use crate::github::Github;
use crate::repo::Repo;

const TOKEN: &str = "gho_testtoken0123456789";

fn from_gh(answer: &str) -> Login {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);

    Login::github_cli(&exec)
}

#[test]
fn the_token_only_travels_on_standard_input() {
    let login = from_gh(&format!("{TOKEN}\n"));
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success("{}\n401 9 1"))]);

    let error = Github::new(&exec, &login)
        .pull(&Repo::nixpkgs(), 1)
        .unwrap_err();

    assert!(matches!(error, GithubError::TokenRefused));

    let call = &runner.calls()[0];

    assert_eq!(call.arg_after("--config"), Some("-"));
    assert_eq!(
        call.input.as_deref(),
        Some("header = \"Authorization: Bearer gho_testtoken0123456789\"\n")
    );
    assert!(!format!("{:?} {login:?} {error}", call.args).contains(TOKEN));
}

#[test]
fn a_token_cannot_add_curl_options() {
    for answer in ["", "a\"\noutput = \"/tmp/x", "a b", "ä"] {
        let login = from_gh(answer);

        assert_eq!(login.curl_config(), None, "{answer:?}");
        assert!(login.problem().is_some());
    }
}

#[test]
fn without_a_login_in_gh_the_requests_stay_anonymous() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(failure("no oauth token found"))]);
    let login = Login::github_cli(&exec);

    assert_eq!(login.curl_config(), None);
    assert_eq!(
        login.problem(),
        Some("Asked GitHub without a login: gh is not logged in to github.com.")
    );
}
