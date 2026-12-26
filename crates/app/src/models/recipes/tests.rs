mod answers;
mod recorded;

use std::path::Path;

use drakeflake_store::OptionDecl;
use serde_json::json;

use super::*;
use crate::hub::EvalError;
use crate::hub::package_policy::{Kind, Problem};
use crate::hub::test_support::{cancelling_hub, local_target, set_target};

const PROFILES: &str = "services.power-profiles-daemon.enable";

fn index(names: &[&str]) -> Arc<drakeflake_store::OptionIndex> {
    Arc::new(drakeflake_store::OptionIndex::from_entries(
        names
            .iter()
            .map(|&name| OptionDecl {
                name: name.into(),
                type_name: "boolean".to_owned(),
                ..OptionDecl::default()
            })
            .collect(),
    ))
}

/// The options of the recipes for Steam and the battery, without the ones that a test leaves out.
fn model() -> RecipesModel {
    model_of(&[
        "programs.steam.enable",
        PROFILES,
        "services.tlp.enable",
        "services.thermald.enable",
    ])
}

fn model_of(options: &[&str]) -> RecipesModel {
    let mut model = RecipesModel::new(cancelling_hub());

    model.handle(RecipesMsg::Index(index(options)));

    // Only now, or the model would remember the recipes in the state folder of the user.
    set_target(&model.hub, Some(local_target(Path::new("/etc/nixos"))));
    model.refresh();
    model
}

fn listed(model: &RecipesModel, id: &str) -> Value {
    let list = model.list();
    let all = list.as_array().unwrap();
    all.iter()
        .find(|recipe| recipe["id"] == id)
        .unwrap()
        .clone()
}

/// Opens a recipe as if the configuration had just been read for it.
fn open(model: &mut RecipesModel, id: &str, seen: Seen) {
    model.open(id.to_owned());
    let reply = model.request.pretend::<_, EvalError>((), Ok(seen));
    model.handle(RecipesMsg::Seen(reply));
    model.refresh();
}

fn unfree() -> Problem {
    Problem {
        attr: "steam".into(),
        kind: Kind::Unfree,
        name: "steam".to_owned(),
        also: vec!["steam-unwrapped".to_owned()],
        vulnerabilities: Vec::new(),
        mergeable: true,
        every: true,
        by_hand: None,
    }
}

/// Runs the posted messages of the changes list as its own model would.
fn staged(model: &RecipesModel) -> drakeflake_recipes::Bundle {
    let mut posted = model.hub.mail().changes.take();
    let Some(ChangesMsg::Recipe(bundle)) = posted.pop() else {
        panic!("nothing was staged");
    };

    bundle
}

#[test]
fn nothing_is_listed_without_options() {
    let mut model = RecipesModel::default();
    model.refresh();

    assert_eq!(model.list(), Value::Null);
    assert_eq!(model.current(), Value::Null);
}

#[test]
fn a_missing_option_is_named() {
    let model = model();
    assert_eq!(
        listed(&model, "flathub")["missing"]["name"],
        "services.flatpak.enable"
    );
}

#[test]
fn an_unfree_package_waits_for_the_consent() {
    let mut model = model();
    let seen = Seen {
        problems: vec![unfree()],
        ..Seen::default()
    };

    open(&mut model, "steam", seen);
    assert_eq!(model.current()["stageable"], false);

    let mut plan = drakeflake_state::ManagedState::default();
    plan.allowed_unfree
        .extend(["steam".to_owned(), "steam-unwrapped".to_owned()]);
    model.hub.set_staged_plan(plan);
    model.refresh();

    assert_eq!(model.current()["stageable"], true);
}

#[test]
fn a_recipe_is_remembered_once_it_is_staged() {
    let mut model = model();
    open(&mut model, "steam", Seen::default());

    model.stage();
    assert_eq!(staged(&model).options.len(), 1);
    assert!(model.memory.get("steam").is_none());

    model.handle(RecipesMsg::Staged(Ok(())));
    assert!(model.memory.get("steam").unwrap().has_staged());

    model.remove();
    model.handle(RecipesMsg::Staged(Ok(())));
    assert!(model.memory.get("steam").is_none());
}

#[test]
fn the_list_tells_a_staged_recipe_from_a_saved_one() {
    let mut model = model();
    open(&mut model, "steam", Seen::default());

    let marks = |recipes: &RecipesModel| {
        let list = recipes.list();
        let steam = list
            .as_array()
            .unwrap()
            .iter()
            .find(|recipe| recipe["id"] == "steam")
            .unwrap();

        (steam["used"] == true, steam["saved"] == true)
    };

    assert_eq!(marks(&model), (false, false));

    model.stage();
    model.handle(RecipesMsg::Staged(Ok(())));
    let mut plan = drakeflake_state::ManagedState::default();
    plan.options.insert(
        "programs.steam.enable".into(),
        drakeflake_state::ManagedOption::typed("boolean", "true"),
    );
    model.hub.set_staged_plan(plan.clone());
    model.refresh();
    assert_eq!(marks(&model), (true, false));

    model.handle(RecipesMsg::Changed(Box::new(plan)));
    model.refresh();
    assert_eq!(marks(&model), (true, true));
}

#[test]
fn a_refused_recipe_is_not_remembered() {
    let mut model = model();
    open(&mut model, "steam", Seen::default());

    model.stage();
    model.handle(RecipesMsg::Staged(Err("no such type".to_owned())));

    assert_eq!(model.error(), "no such type");
    assert!(model.memory.get("steam").is_none());
}

#[test]
fn a_conflict_has_to_be_solved_first() {
    let mut model = model();
    let seen = Seen {
        values: [(PROFILES.into(), json!(true))].into(),
        ..Seen::default()
    };

    open(&mut model, "battery", seen);
    model.answer("tool".to_owned(), "tlp".to_owned());
    assert_eq!(model.current()["conflicts"][0]["option"], PROFILES);
    assert_eq!(model.current()["stageable"], false);

    model.turn_off(PROFILES.to_owned(), true);
    assert_eq!(model.current()["stageable"], true);

    model.turn_off(PROFILES.to_owned(), false);
    assert_eq!(model.current()["stageable"], false);
}

#[test]
fn a_reload_keeps_the_answers_and_reads_the_values_again() {
    let mut model = model();
    open(&mut model, "battery", Seen::default());
    model.answer("tool".to_owned(), "tlp".to_owned());

    model.handle(RecipesMsg::Reset(Reload::SameFlake));
    model.refresh();
    assert_eq!(model.current(), Value::Null);

    model.handle(RecipesMsg::Index(index(&["services.tlp.enable", PROFILES])));
    model.refresh();
    assert!(model.looking());
    assert_eq!(model.current()["known"], false);
    assert_eq!(model.current()["questions"][0]["answer"], "tlp");

    model.handle(RecipesMsg::Reset(Reload::OtherFlake));
    model.refresh();
    assert_eq!(model.current(), Value::Null);
}

#[test]
fn a_tick_alone_stages_nothing() {
    let mut model = model();
    open(&mut model, "steam", Seen::default());

    model.tick("sign-in".to_owned());
    assert_eq!(model.current()["steps"][0]["ticked"], true);
    assert_eq!(model.current()["used"], false);
    assert_eq!(model.current()["stageable"], true);
}
