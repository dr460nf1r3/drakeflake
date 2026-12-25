use drakeflake_exec::testing::{Call, ScriptedRunner, failure as failed, success};

use super::*;

const METADATA: &str = include_str!("../../../../tests/fixtures/inputs/metadata.json");

fn answer(call: &Call, modules: &str) -> drakeflake_exec::Captured {
    let asked = call.args.last().unwrap().to_string_lossy().into_owned();

    match asked.split_once('#') {
        None => success(METADATA),
        Some((_, "nixosModules")) => success(modules),
        Some((_, "overlays")) => failed("error: cannot build during evaluation"),
        Some((flake, kind)) => failed(&format!(
            "error: flake '{flake}' does not provide attribute 'packages.x86_64-linux.{kind}' or '{kind}'"
        )),
    }
}

fn sops() -> FlakeReference {
    "github:Mic92/sops-nix".parse().unwrap()
}

#[test]
fn an_offer_names_what_is_there_and_what_cannot_be_read() {
    let (runner, exec) = ScriptedRunner::start(|call| Ok(answer(call, r#"["default","sops"]"#)));

    let offer = read_offer(&Nix::new(exec), &sops()).unwrap();

    assert_eq!(offer.description, "Integrates sops into nixos");
    assert_eq!(offer.last_modified, Some(1_796_704_025));
    assert_eq!(offer.inputs, ["nixpkgs"]);
    assert_eq!(
        offer.outputs,
        [Output {
            kind: "nixosModules".to_owned(),
            names: vec!["default".to_owned(), "sops".to_owned()],
        }]
    );
    assert_eq!(offer.unread, ["overlays"]);

    for call in runner.calls() {
        assert!(call.has_arg("--no-accept-flake-config"));
        assert!(!call.has_arg("--impure"));
        assert_eq!(call.has_arg("eval"), call.has_arg("--reference-lock-file"));
        assert_eq!(call.args[call.args.len() - 2], "--");
    }
}

#[test]
fn a_flake_that_is_not_there_is_an_error() {
    let (_runner, exec) =
        ScriptedRunner::start(|_| Ok(failed("error: unable to download: HTTP error 404")));

    let error = read_offer(&Nix::new(exec), &sops()).unwrap_err();
    assert!(error.to_string().contains("404"));
}

#[test]
fn the_revision_that_was_checked_is_evaluated() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        if let Some(at) = call
            .args
            .iter()
            .position(|arg| arg == "--reference-lock-file")
        {
            let lock = std::fs::read_to_string(&call.args[at + 1]).unwrap();
            assert!(lock.contains("f20cd90e28fe0403873f473b29e42662cd86e8c4"));
        }

        Ok(answer(call, "[]"))
    });

    read_offer(&Nix::new(exec), &sops()).unwrap();

    for call in runner.calls().iter().filter(|call| call.has_arg("eval")) {
        let installable = call.args.last().unwrap().to_string_lossy();

        assert!(
            installable
                .starts_with("github:Mic92/sops-nix/031cadb3ecf121a36c6808fd920bc7475e4215e7#")
        );
        assert!(call.has_arg("--no-update-lock-file"));
    }
}

#[test]
fn a_flake_that_names_a_folder_of_this_machine_is_never_evaluated() {
    let mut metadata: Value = serde_json::from_str(METADATA).unwrap();
    metadata["locks"]["nodes"]["nixpkgs"]["locked"] =
        serde_json::json!({ "path": "/home/me", "type": "path" });
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&metadata.to_string()))]);

    let error = read_offer(&Nix::new(exec), &sops()).unwrap_err();

    assert!(matches!(error, FlakeError::Misplaced(_)), "{error}");
    assert_eq!(runner.calls().len(), 1);
}
