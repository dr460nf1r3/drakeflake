use drakeflake_exec::ExecError;
use drakeflake_flake::FlakeError;
use drakeflake_flake::lock::LockedInput;

use super::*;
use crate::hub::changeset::{Affects, ChangeSet, FileChange};
use crate::hub::checkup::inputs::refusal::{Reason, Refusal};

fn inputs(names: &[&str]) -> Vec<LockedInput> {
    names
        .iter()
        .map(|name| LockedInput {
            name: (*name).to_owned(),
            ..LockedInput::default()
        })
        .collect()
}

fn offer() -> Offer {
    Offer {
        reference: "github:Mic92/sops-nix".parse().unwrap(),
        description: "Secrets".to_owned(),
        last_modified: Some(1),
        inputs: vec!["nixpkgs".to_owned(), "systems".to_owned()],
        outputs: Vec::new(),
        unread: Vec::new(),
    }
}

fn plan(after: After, refusal: Option<Refusal>) -> InputPlan {
    InputPlan {
        name: "sops-nix".to_owned(),
        changes: ChangeSet::new(
            vec![FileChange {
                file: "flake.nix".to_owned(),
                before: String::new(),
                after: String::new(),
                diff: "@@".to_owned(),
            }],
            Affects::Anything,
        ),
        after,
        refusal,
    }
}

#[test]
fn only_inputs_the_flake_has_can_be_followed() {
    let mut adding = Adding::default();
    adding.handle(AddingMsg::Offered(Ok(offer())));

    let shown = adding.json("", &inputs(&["nixpkgs", "home-manager"]));
    assert_eq!(shown["offer"]["name"], "sops-nix");
    assert_eq!(shown["offer"]["follows"], json!(["nixpkgs"]));
    assert_eq!(shown["offer"]["inputs"], json!(["nixpkgs", "systems"]));
}

#[test]
fn a_choice_becomes_a_request_only_when_every_name_is_valid() {
    let mut adding = Adding::default();
    let chosen = json!({
        "name": "sops",
        "follows": ["nixpkgs"],
        "modules": ["nixosModules:sops"],
    });

    assert_eq!(adding.request(&chosen).unwrap_err(), "Read a flake first.");
    adding.handle(AddingMsg::Offered(Ok(offer())));

    let request = adding.request(&chosen).unwrap();
    assert_eq!(request.modules[0].to_string(), "sops:nixosModules:sops");
    assert_eq!(request.reference, offer().reference);

    for module in ["packages:sops", "nixosModules:", "nixosModules"] {
        let refused = json!({ "name": "sops", "follows": [], "modules": [module] });
        assert!(adding.request(&refused).is_err(), "{module}");
    }
}

#[test]
fn a_plan_names_its_modules_or_why_they_are_left_out() {
    let mut adding = Adding::default();
    let modules = vec!["sops-nix:nixosModules:sops".parse().unwrap()];
    adding.handle(AddingMsg::Planned(Ok(plan(After::Stage(modules), None))));

    let shown = &adding.json("", &[])["plan"];
    assert_eq!(shown["modules"], json!(["nixosModules.sops"]));
    assert_eq!(shown["changes"][0]["file"], "flake.nix");
    assert_eq!(shown["removes"], false);

    let refusal = Refusal {
        reason: Reason::NoInputs,
        host: "alpha".into(),
        lines: "imports = [ ];".to_owned(),
    };

    adding.handle(AddingMsg::Planned(Ok(plan(
        After::Stage(Vec::new()),
        Some(refusal),
    ))));

    assert_eq!(
        adding.json("", &[])["plan"]["refusal"],
        json!({ "reason": "no-inputs", "host": "alpha", "lines": "imports = [ ];" })
    );

    adding.handle(AddingMsg::Planned(Ok(plan(After::Drop, None))));
    assert_eq!(adding.json("", &[])["plan"]["removes"], true);
}

#[test]
fn a_failure_keeps_the_offer_and_the_lines_to_paste() {
    let mut adding = Adding::default();
    adding.handle(AddingMsg::Offered(Ok(offer())));
    adding.handle(AddingMsg::Planned(Err(PlanFailure::ByHand(
        "sops.url".to_owned(),
    ))));

    let shown = adding.json("", &[]);
    assert_eq!(shown["lines"], "sops.url");
    assert_ne!(shown["error"], "");

    adding.forget_plan();
    let kept = adding.json("", &[]);
    assert_eq!((&kept["lines"], &kept["error"]), (&json!(""), &json!("")));
    assert!(kept["offer"].is_object());

    adding.stop();
    assert!(adding.json("", &[])["offer"].is_null());
}

#[test]
fn only_a_written_change_is_done() {
    let mut adding = Adding::default();
    adding.handle(AddingMsg::Applied(Outcome::Succeeded));
    assert_eq!(adding.json("", &[])["done"], true);

    adding.stop();
    adding.handle(AddingMsg::Applied(Outcome::Failed));

    let shown = adding.json("", &[]);
    assert_eq!(shown["done"], false);
    assert_ne!(shown["error"], "");
}

#[test]
fn a_bad_reference_is_refused_without_a_run() {
    let hub = Arc::new(Hub::default());
    let mut adding = Adding::default();
    adding.look_up(&hub, "--impure");

    let shown = adding.json("", &[]);
    assert_eq!(shown["running"], false);
    assert_ne!(shown["error"], "");

    adding.handle(AddingMsg::Offered(Err(FlakeError::Exec(
        ExecError::Cancelled(None),
    ))));
    assert!(adding.json("", &[])["offer"].is_null());
}
