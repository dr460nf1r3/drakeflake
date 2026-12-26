use drakeflake_recipes::{Bundle, PackageMove};
use drakeflake_state::ManagedOption;

use super::model_with_managed;
use crate::hub::recipes::RecipesMsg;
use crate::models::changes::ChangeModel;

fn bundle(input: &str) -> Bundle {
    Bundle {
        options: vec![
            ("a.enable".into(), None),
            (
                "b.port".into(),
                Some(ManagedOption::typed("signed integer", input)),
            ),
        ],
        packages: vec![PackageMove {
            attr: "steam".into(),
            home: Some("alice".into()),
            add: true,
        }],
    }
}

fn answer(model: &ChangeModel) -> Result<(), String> {
    let mut answers = model
        .hub
        .mail()
        .recipes
        .take()
        .into_iter()
        .filter_map(|message| {
            if let RecipesMsg::Staged(result) = message {
                Some(result)
            } else {
                None
            }
        });

    answers.next().unwrap()
}

#[test]
fn a_recipe_is_staged_as_a_whole() {
    let mut model = model_with_managed();
    model.stage_recipe(bundle("80"));

    assert_eq!(answer(&model), Ok(()));
    let plan = model.plan();
    assert!(!plan.options.contains_key("a.enable"));
    assert_eq!(plan.options["b.port"].input, "80");
    assert!(plan.home_packages["alice"].contains("steam"));
}

#[test]
fn one_refused_setting_takes_back_the_others() {
    let mut model = model_with_managed();
    let before = model.plan();
    model.stage_recipe(bundle("not a number"));

    assert!(answer(&model).unwrap_err().starts_with("b.port: "));
    assert_eq!(model.plan(), before);
}
