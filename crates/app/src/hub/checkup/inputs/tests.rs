use drakeflake_exec::Context;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_plan::HEADER;
use drakeflake_state::ManagedState;

use super::refusal::Reason;
use super::*;
use crate::hub::apply::render_plan;
use crate::hub::test_support::{local_target, set_target};

const FLAKE: &str = r#"{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs";
  inputs.disko.url = "github:nix-community/disko";
  outputs = { nixpkgs, ... }: { };
}
"#;

const LOCK: &str = r#"{
  "nodes": {
    "root": { "inputs": { "nixpkgs": "nixpkgs", "disko": "disko" } },
    "nixpkgs": { "locked": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "1" }, "original": { "type": "github", "owner": "NixOS", "repo": "nixpkgs" } },
    "disko": { "locked": { "type": "github", "owner": "nix-community", "repo": "disko", "rev": "2" }, "original": { "type": "github", "owner": "nix-community", "repo": "disko" } }
  },
  "root": "root",
  "version": 7
}"#;

const STORE: &str = "/nix/store/4c7jh9b6mws4v7m978iil3hg3w5jy2ab-source";

fn flake(text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(FLAKE_FILE), text).unwrap();
    std::fs::write(dir.path().join("flake.lock"), LOCK).unwrap();
    dir
}

fn hub_at(dir: &Path, exec: Context) -> Hub {
    let hub = Hub::with_context(exec);
    set_target(&hub, Some(local_target(dir)));
    hub
}

/// The hosts `box` and `alpha`. Only `alpha` answers `args` when asked for its module arguments.
fn two_hosts(call: &Call, args: &str) -> String {
    let asked = |text: &str| {
        call.args
            .iter()
            .any(|arg| arg.to_string_lossy().contains(text))
    };

    if asked("darwinConfigurations") {
        "[]".to_owned()
    } else if !asked("takes_inputs") {
        r#"["alpha", "box"]"#.to_owned()
    } else if asked("alpha") {
        args.to_owned()
    } else {
        r#"{"files":[],"takes_inputs":true,"has_home_manager":true}"#.to_owned()
    }
}

fn plan(
    text: &str,
    name: &str,
    module: &str,
    alpha: &'static str,
) -> Result<InputPlan, PlanFailure> {
    let dir = flake(text);
    let (_runner, exec) = ScriptedRunner::start(move |call| {
        Ok(if call.program == "git" {
            success("@@ -1 +1 @@")
        } else if alpha.is_empty()
            && call
                .args
                .iter()
                .any(|arg| arg.to_string_lossy().contains("alpha"))
        {
            failure("error: it does not evaluate")
        } else {
            success(&two_hosts(call, alpha))
        })
    });

    let hub = hub_at(dir.path(), exec);

    added(
        &hub,
        &hub.nix(),
        &local_target(dir.path()),
        InputRequest {
            name: name.to_owned(),
            reference: "github:Mic92/sops-nix".parse().unwrap(),
            follows: vec!["nixpkgs".to_owned()],
            modules: vec![format!("{name}:{module}").parse().unwrap()],
        },
    )
}

#[test]
fn a_new_input_is_written_and_its_module_staged() {
    let plan = plan(
        FLAKE,
        "sops-nix",
        "nixosModules:sops",
        r#"{"files":[],"takes_inputs":false,"has_home_manager":false}"#,
    )
    .unwrap();

    assert_eq!(plan.refusal, None);
    assert_eq!(
        plan.after,
        After::Stage(vec!["sops-nix:nixosModules:sops".parse().unwrap()])
    );

    let [change] = plan.changes.own() else {
        panic!("only flake.nix changes");
    };

    assert_eq!(
        (change.file.as_str(), change.before.as_str()),
        (FLAKE_FILE, FLAKE)
    );
    assert!(change.after.contains("github:Mic92/sops-nix"));
    assert!(change.after.contains("follows = \"nixpkgs\""));
}

#[test]
fn another_host_with_the_generated_file_can_refuse_the_module() {
    let files = [
        r#"{"files":["/nix/store/4c7jh9b6mws4v7m978iil3hg3w5jy2ab-source/drakeflake.nix"],"takes_inputs":false,"has_home_manager":true}"#,
        "",
    ];

    let reasons = files.map(|alpha| {
        assert!(alpha.is_empty() || alpha.contains(STORE));
        let plan = plan(FLAKE, "sops-nix", "nixosModules:sops", alpha).unwrap();
        assert_eq!(plan.after, After::Stage(Vec::new()));
        assert_eq!(plan.changes.files().count(), 1);

        let refusal = plan.refusal.unwrap();
        assert_eq!(refusal.host.as_str(), "alpha");
        assert_eq!(
            refusal.lines,
            "imports = [ inputs.sops-nix.nixosModules.sops ];"
        );
        refusal.reason
    });

    assert_eq!(reasons, [Reason::NoInputs, Reason::Unknown]);
}

#[test]
fn a_flake_that_cannot_be_edited_gets_the_lines_to_paste() {
    let failure = plan(
        "{ inputs = import ./inputs.nix; outputs = { ... }: { }; }",
        "sops-nix",
        "nixosModules:sops",
        "",
    )
    .unwrap_err();

    assert!(
        matches!(&failure, PlanFailure::ByHand(lines) if lines.contains("github:Mic92/sops-nix")),
        "{failure:?}"
    );
}

#[test]
fn a_name_is_taken_only_once() {
    assert!(matches!(
        plan(FLAKE, "disko", "nixosModules:disko", ""),
        Err(PlanFailure::Taken(name)) if name == "disko"
    ));
}

fn removal(files: &[(&str, &str)]) -> Result<InputPlan, PlanFailure> {
    let dir = flake(FLAKE);

    for (file, text) in files {
        std::fs::write(dir.path().join(file), text).unwrap();
    }

    let (_runner, exec) = ScriptedRunner::start(|call| {
        Ok(
            if call
                .input
                .as_deref()
                .is_some_and(|text| text.contains("undefined"))
            {
                failure("error: undefined variable")
            } else if call.program == "nix-instantiate" || call.has_arg("--no-index") {
                success("@@ -1 +1 @@")
            } else {
                failure("no git repository")
            },
        )
    });

    let hub = hub_at(dir.path(), exec);
    removed(
        &hub,
        &hub.nix(),
        &local_target(dir.path()),
        "disko".to_owned(),
    )
}

fn generated(module: &str) -> String {
    let state = ManagedState {
        flake_modules: [module.parse().unwrap()].into(),
        ..ManagedState::default()
    };

    let hub = Hub::default();
    let dir = tempfile::tempdir().unwrap();
    set_target(&hub, Some(local_target(dir.path())));
    render_plan(hub.session(), &state).unwrap().1.entry
}

#[test]
fn an_input_that_the_flake_itself_uses_stays() {
    let used = FLAKE.replace(
        "{ nixpkgs, ... }: { }",
        "{ nixpkgs, disko, ... }: { undefined = disko; }",
    );

    let failure = removal(&[(FLAKE_FILE, &used)]).unwrap_err();
    assert!(
        matches!(&failure, PlanFailure::Used(files) if files == &[FLAKE_FILE]),
        "{failure}"
    );
}

#[test]
fn an_input_in_use_stays() {
    let failure = removal(&[("disks.nix", "{ inputs, ... }: { a = inputs.disko; }")]).unwrap_err();
    assert!(matches!(&failure, PlanFailure::Used(files) if files == &["disks.nix"]));
    assert!(failure.to_string().contains("disks.nix"));
}

#[test]
fn the_generated_file_lets_go_of_the_input() {
    let text = generated("disko:nixosModules:disko");
    assert!(text.starts_with(HEADER) && text.contains("inputs.disko.nixosModules.disko"));

    let plan = removal(&[("drakeflake.nix", &text)]).unwrap();
    let files: Vec<&str> = plan.changes.files().map(|it| it.file.as_str()).collect();

    assert_eq!(files, [FLAKE_FILE, "drakeflake.nix"]);
    assert_eq!(plan.after, After::Drop);
    assert!(
        plan.changes
            .files()
            .all(|change| !change.after.contains("disko"))
    );
}

#[test]
fn a_generated_file_with_other_modules_is_left_alone() {
    let text = generated("stylix:nixosModules:stylix");
    let plan = removal(&[("drakeflake.nix", &text)]).unwrap();
    assert_eq!(plan.changes.files().count(), 1);
}
