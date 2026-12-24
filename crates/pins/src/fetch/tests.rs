use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const REV: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";
const HASH: &str = "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=";

fn target() -> Target {
    Target {
        flake: "/etc/nixos".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    }
}

fn pull() -> Origin {
    Origin::Pull(605_218)
}

fn pin() -> Pin {
    Pin {
        rev: REV.parse().unwrap(),
        hash: HASH.parse().unwrap(),
        date: 1_797_958_500,
    }
}

fn answering(answer: &str) -> (std::sync::Arc<ScriptedRunner>, Context) {
    ScriptedRunner::answering(vec![Ok(success(answer))])
}

#[test]
fn the_newest_commit_comes_from_the_branch_or_the_pull_request() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(&format!("{REV}\trefs/pull/605218/head\n"))),
        Ok(success(&format!("{REV}\trefs/heads/nixos-unstable\n"))),
        Ok(success(&format!("{REV}\trefs/heads/master\n"))),
    ]);

    let nix = Nix::new(exec);

    for origin in [
        pull(),
        Origin::Channel("nixos-unstable".parse().unwrap()),
        Origin::Hardware,
    ] {
        assert_eq!(newest(&nix, &origin).unwrap().as_str(), REV);
    }

    assert!(runner.calls()[2].has_arg("https://github.com/NixOS/nixos-hardware"));
}

#[test]
fn a_channel_that_does_not_exist_is_an_error() {
    let (_, exec) = answering("");
    let origin = Origin::Channel("nixos-99.99".parse().unwrap());

    assert!(matches!(
        newest(&Nix::new(exec), &origin),
        Err(PinsError::Github(GithubError::NotFound))
    ));
}

#[test]
fn a_download_keeps_the_hash_and_the_date() {
    let (runner, exec) = answering(&format!(
        r#"{{"hash":"{HASH}","locked":{{"lastModified":1797958500}},"storePath":"/nix/store/x-source"}}"#
    ));

    let fetched = fetch(&Nix::new(exec), &target(), &pull(), pin().rev).unwrap();

    assert_eq!(fetched.pin, pin());
    assert_eq!(fetched.path, Path::new("/nix/store/x-source"));
    assert!(runner.calls()[0].has_arg(format!(
        "https://github.com/NixOS/nixpkgs/archive/{REV}.tar.gz"
    )));
}

#[test]
fn a_hash_of_another_kind_is_refused() {
    let (_, exec) =
        answering(r#"{"hash":"sha1-x","locked":{"lastModified":1},"storePath":"/nix/store/x"}"#);

    assert!(matches!(
        fetch(&Nix::new(exec), &target(), &pull(), pin().rev),
        Err(PinsError::BadAnswer(_))
    ));
}

#[test]
fn a_package_that_is_not_in_the_source_is_named() {
    let (_, exec) = answering(r#"{"hello":"2.12.3","gone":null}"#);
    let (hello, gone) = (PackageAttr::from("hello"), PackageAttr::from("gone"));
    let error = versions(
        &Nix::new(exec),
        &target(),
        &pull(),
        &pin(),
        &[&hello, &gone],
    );

    assert_eq!(
        error.unwrap_err().to_string(),
        "There is no package “gone” in nixpkgs #605218."
    );
}
