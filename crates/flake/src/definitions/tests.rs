use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

fn answered(answer: &'static str) -> Option<Definitions> {
    let (runner, exec) = ScriptedRunner::start(move |_| Ok(success(answer)));

    let target = Target {
        flake: "/flake".to_owned(),
        host: "testhost".into(),
        ..Target::default()
    };

    let found = definitions(&Nix::new(exec), &target, &"a.\"b.c\"".into()).unwrap();
    let calls = runner.calls();
    let apply = calls[0].arg_after("--apply").unwrap();

    assert!(apply.contains(r#"[\"a\",\"b.c\"]"#), "{apply}");
    found
}

/// Recorded with the test flake.
#[test]
fn the_files_and_the_default_are_told() {
    assert_eq!(
        answered(r#"{"default":false,"files":["/nix/store/fad-source/values.nix"]}"#),
        Some(Definitions {
            has_default: false,
            files: vec!["/nix/store/fad-source/values.nix".to_owned()],
        })
    );
    assert_eq!(answered("null"), None);
}
