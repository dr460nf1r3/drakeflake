use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use serde_json::json;

use super::*;

const HASH: &str = "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=";
const COMMIT: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";

fn facts(changes: &serde_json::Value) -> UpstreamFacts {
    let mut facts = json!({
        "name": "tool-1.2", "owner": "owner", "repo": "tool", "at": "v1.2",
        "plain": true, "hashed": [], "patches": [],
    });

    facts
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    serde_json::from_value(facts).unwrap()
}

fn refused(changes: &serde_json::Value) -> Option<SourceRefusal> {
    let facts = facts(changes);
    refusal(&facts, PresentSource::of(&facts, "1.2").as_ref())
}

fn fetched(typed: &str, version: &str, hash: &str) -> Result<FetchedSource, SourceError> {
    let present = PresentSource::of(&facts(&json!({})), version).unwrap();
    let answer = json!({"hash": hash, "storePath": "/nix/store/x-source", "locked": {"lastModified": 1_i32}});

    let (_runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(&answer.to_string())),
        Ok(success("/nix/store/x-source\t   4096\n")),
    ]);

    fetch_source(&Nix::new(exec), &Target::default(), &present, typed)
}

#[test]
fn only_a_plain_source_from_github_with_one_hash_can_change() {
    assert_eq!(refused(&json!({})), None);
    assert_eq!(
        refused(&json!({"hashed": ["cargoDeps", "x"]})),
        Some(SourceRefusal::SecondHash("cargoDeps".to_owned()))
    );
    assert_eq!(
        refused(&json!({"owner": null})),
        Some(SourceRefusal::NotGithub)
    );
    assert_eq!(
        refused(&json!({"owner": "a\"b"})),
        Some(SourceRefusal::NotGithub)
    );
    assert_eq!(
        refused(&json!({"plain": false})),
        Some(SourceRefusal::Special)
    );
}

#[test]
fn a_tag_and_a_commit_become_a_version() {
    let tag = fetched(" v1.3 ", "1.2", HASH).unwrap();
    assert_eq!(tag.change.version.as_str(), "1.3");
    assert_eq!(tag.change.hash.as_str(), HASH);
    assert_eq!(tag.bytes, Some(4096));
    assert_eq!(
        tag.change.from.archive(),
        "https://github.com/owner/tool/archive/refs/tags/v1.3.tar.gz"
    );

    for version in ["1.2", "1.2-unstable-2026-01-01"] {
        let commit = fetched(COMMIT, version, HASH).unwrap();
        assert_eq!(commit.change.version.as_str(), "1.2-unstable-eb56310");
        assert_eq!(
            commit.change.from.archive(),
            format!("https://github.com/owner/tool/archive/{COMMIT}.tar.gz")
        );
    }
}

#[test]
fn hostile_names_are_refused_before_a_download() {
    for typed in [
        "", "${x}", "v1\"", "../v1", "a/../b", "v1\nv2", "-v1", "v1?x", "v1#x",
    ] {
        assert!(
            matches!(fetched(typed, "1.2", HASH), Err(SourceError::Name(_))),
            "{typed}"
        );
    }

    assert!(matches!(
        fetched("nightly", "1.2", HASH),
        Err(SourceError::NoVersion(_))
    ));
}

#[test]
fn only_a_valid_hash_is_accepted() {
    for hash in [
        "",
        "sha1-x",
        "sha512-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=",
        "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig",
        "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74\"g=",
        "0000000000000000000000000000000000000000000000000000",
    ] {
        assert!(
            matches!(fetched("v1.3", "1.2", hash), Err(SourceError::Name(_))),
            "{hash}"
        );
    }
}

#[test]
fn a_tag_that_does_not_exist_is_an_error() {
    let present = PresentSource::of(&facts(&json!({})), "1.2").unwrap();
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(failure("error: HTTP error 404"))]);
    let error = fetch_source(&Nix::new(exec), &Target::default(), &present, "v9").unwrap_err();

    assert!(error.to_string().contains("404"), "{error}");
    assert_eq!(runner.calls().len(), 1);
}
