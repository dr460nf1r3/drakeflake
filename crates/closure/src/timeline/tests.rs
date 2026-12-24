use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const FIRST: &str = "/nix/store/a-firefox-140.0\n/nix/store/b-hello-2.12\n/nix/store/c-etc\n/nix/store/g-unit-hello-.service\n/nix/store/h-etc-hello-preset-00\n";
const SECOND: &str = "/nix/store/d-firefox-141.0\n/nix/store/e-firefox-141.0-fish-completions\n/nix/store/b-hello-2.12\n";
const THIRD: &str = "/nix/store/d-firefox-141.0\n/nix/store/f-firefox-unwrapped-141.0\n";

fn system(id: u32) -> System {
    System {
        id,
        date: Some(u64::from(id) * 100),
        path: PathBuf::from(format!("/nix/store/{id}-nixos-system")),
    }
}

fn step(id: u32, before: &[&str], after: &[&str], oldest: bool) -> Step {
    let versions = |list: &[&str]| list.iter().map(|&version| version.to_owned()).collect();

    Step {
        id,
        date: Some(u64::from(id) * 100),
        before: versions(before),
        after: versions(after),
        oldest,
    }
}

fn timeline() -> Timeline {
    let (_runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(FIRST)),
        Ok(success(SECOND)),
        Ok(success(THIRD)),
    ]);

    Timeline::read(&exec, vec![system(9), system(7), system(8)]).unwrap()
}

#[test]
fn only_generations_with_other_versions_are_steps() {
    let timeline = timeline();

    assert_eq!(
        timeline.find("hello"),
        [(
            "hello",
            [
                step(7, &[], &["2.12"], true),
                step(9, &["2.12"], &[], false)
            ]
            .as_slice()
        )]
    );
}

#[test]
fn the_exact_name_comes_first() {
    let timeline = timeline();
    let found = timeline.find(" Firefox ");

    assert_eq!(
        found.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        ["firefox", "firefox-unwrapped"]
    );
    assert_eq!(
        found.first().unwrap().1,
        [
            step(7, &[], &["140.0"], true),
            step(8, &["140.0"], &["141.0"], false)
        ]
    );
}

#[test]
fn an_empty_search_finds_nothing() {
    assert_eq!(timeline().find("  ").len(), 0);
}

#[test]
fn a_generation_nix_cannot_read_is_an_error() {
    let (_runner, exec) =
        ScriptedRunner::answering(vec![Ok(success(FIRST)), Ok(failure("error: no such path"))]);

    let error = Timeline::read(&exec, vec![system(7), system(8)]).unwrap_err();
    assert!(error.to_string().contains("no such path"), "{error}");
}
