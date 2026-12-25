use drakeflake_exec::testing::{ScriptedRunner, failure as failed, success};
use serde_json::json;

use super::*;
use crate::flake_target::SystemKind;

const OWN: &str = "/nix/store/aaaa-source/configuration.nix";

fn target() -> Target {
    Target {
        flake: "github:example/system".to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    }
}

fn option(name: &str, files: &[&str], fix: Fix) -> Problem {
    Problem::Option {
        name: name.into(),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        fix,
    }
}

#[test]
fn a_renamed_option_gives_both_names_and_every_file() {
    let found = notice(
        &format!(
            "The option `services.xserver.layout' defined in `{OWN}' and `/nix/store/b/keys.nix, via option flake.modules' has been renamed to `services.xserver.xkb.layout'."
        ),
        false,
    );

    assert_eq!(
        found.problem,
        option(
            "services.xserver.layout",
            &[OWN, "/nix/store/b/keys.nix"],
            Fix::Rename("services.xserver.xkb.layout".into())
        )
    );
}

#[test]
fn an_option_with_another_type_has_to_be_rewritten() {
    let found = notice(
        &format!(
            "The option `a.b' defined in `{OWN}' has been changed to `a.c' that has a different type. Please read `a.c' documentation and update your configuration accordingly."
        ),
        false,
    );

    assert_eq!(
        found.problem,
        option("a.b", &[OWN], Fix::Rewrite("a.c".into()))
    );
}

#[test]
fn a_removed_option_keeps_the_advice() {
    let found = notice(
        &format!(
            "The option definition `sound.enable' in `{OWN}' no longer has any effect; please remove it.\nSee `hardware.alsa'.\n\n"
        ),
        true,
    );

    assert_eq!(found.problem, option("sound.enable", &[OWN], Fix::Remove));
    assert_eq!(found.text, "See `hardware.alsa'.");
    assert!(found.blocks);
}

#[test]
fn a_home_manager_message_names_the_user() {
    let found = notice(
        &format!(
            "alice profile: The option `programs.git.userName' defined in `{OWN}' has been renamed to `programs.git.settings.user.name'."
        ),
        false,
    );

    assert_eq!(
        found.problem,
        option(
            "home-manager.users.alice.programs.git.userName",
            &[OWN],
            Fix::Rename("home-manager.users.alice.programs.git.settings.user.name".into())
        )
    );
}

#[test]
fn any_other_message_stays_as_it_is() {
    for text in [
        "alice profile: pick a shell",
        "The option `x' is a bad idea.",
    ] {
        let found = notice(text, false);

        assert_eq!(found.problem, Problem::Other);
        assert_eq!(found.text, text);
    }
}

#[test]
fn failed_checks_come_first_and_general_warnings_last() {
    let rename = format!("The option `a' defined in `{OWN}' has been renamed to `b'.");
    let answer = json!({ "warnings": ["later", rename], "failed": ["first"] }).to_string();
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&answer))]);

    let notices =
        upgrade_notices(&Nix::new(exec), &target(), Some(Path::new("/tmp/new.lock"))).unwrap();

    let texts: Vec<_> = notices.iter().map(|notice| notice.text.as_str()).collect();
    assert_eq!(texts, ["first", "", "later"]);
    assert!(runner.calls()[0].has_arg("/tmp/new.lock"));
}

#[test]
fn an_unknown_option_is_a_notice_and_another_failure_is_an_error() {
    let unknown = format!(
        "error: The option `services.gone' does not exist. Definition values:\n       - In `{OWN}':\n           {{\n             enable = true;\n           }}"
    );

    let (_, exec) = ScriptedRunner::answering(vec![
        Ok(failed(&unknown)),
        Ok(failed("error: undefined variable 'x'")),
    ]);

    let nix = Nix::new(exec);

    let notices = upgrade_notices(&nix, &target(), None).unwrap();
    assert_eq!(
        notices[0].problem,
        option("services.gone", &[OWN], Fix::Unknown)
    );

    let error = upgrade_notices(&nix, &target(), None).unwrap_err();
    assert!(error.to_string().contains("undefined variable"));
}

#[test]
fn the_failed_assertions_of_a_home_come_from_its_error() {
    let stderr = "error:\n       … while calling a builtin\n\n       error:\n       Failed assertions:\n       - The option definition `programs.old' in `/nix/store/a-source/home.nix' no longer has any effect; please remove it.\n       Use programs.new.\n       - Two editors are the default.\n";
    let (_, exec) = ScriptedRunner::answering(vec![Ok(failed(stderr))]);
    let found = upgrade_notices(&Nix::new(exec), &target(), None).unwrap();

    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|notice| notice.blocks));
    assert!(
        matches!(&found[0].problem, Problem::Option { name, files: _, fix: _ } if *name == "programs.old")
    );
    assert_eq!(found[1].text, "Two editors are the default.");
}
