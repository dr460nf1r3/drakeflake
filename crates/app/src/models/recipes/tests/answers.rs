use drakeflake_recipes::{Problem, recipes};

use super::*;
use crate::hub::test_support::script_cases;

const WORDS: &str = include_str!("../../../../../../src/qml/pages/recipes/words.js");

const SSH: [&str; 4] = [
    "services.openssh.enable",
    "services.openssh.settings.PasswordAuthentication",
    "services.openssh.settings.KbdInteractiveAuthentication",
    "users.users.<name>.openssh.authorizedKeys.keys",
];

fn ssh() -> RecipesModel {
    let mut model = model_of(&SSH);
    model.handle(RecipesMsg::Users(vec![drakeflake_flake::PackageUser {
        name: "alice".into(),
        home: false,
        packages: Vec::new(),
    }]));

    open(&mut model, "ssh-login", Seen::default());
    model
}

#[test]
fn a_private_key_is_neither_staged_nor_remembered() {
    let mut model = ssh();
    model.answer("passwords".to_owned(), "yes".to_owned());
    assert_eq!(model.current()["stageable"], true);

    let key = "-----BEGIN OPENSSH PRIVATE KEY-----";
    model.answer("key".to_owned(), key.to_owned());

    assert_eq!(model.current()["questions"][0]["problem"], "private-key");
    assert_eq!(model.current()["stageable"], false);

    model.tick("try".to_owned());
    let remembered = serde_json::to_string(&model.memory).unwrap();
    assert!(!remembered.contains("PRIVATE KEY"), "{remembered}");
}

#[test]
fn answers_that_lock_everyone_out_are_not_staged() {
    let mut model = ssh();
    assert_eq!(model.current()["stageable"], false);
    assert_eq!(model.current()["refusals"].as_array().unwrap().len(), 1);

    model.answer("passwords".to_owned(), "yes".to_owned());
    assert_eq!(model.current()["stageable"], true);
    assert_eq!(model.current()["refusals"], json!([]));
}

#[test]
fn a_licence_is_accepted_by_the_user() {
    let mut model = model_of(&[
        "hardware.graphics.enable",
        "services.xserver.videoDrivers",
        "hardware.nvidia.open",
        "hardware.nvidia.branch",
    ]);

    open(&mut model, "nvidia", Seen::default());
    assert_eq!(model.current()["stageable"], true);

    model.answer("card".to_owned(), "kepler".to_owned());
    assert_eq!(model.current()["stageable"], false);

    model.tick("license".to_owned());
    assert_eq!(model.current()["stageable"], true);
}

#[test]
fn the_page_has_words_for_everything() {
    let known = script_cases(WORDS);
    let mut names = Vec::new();

    for recipe in recipes() {
        names.push(serde_json::to_value(recipe.category).unwrap());

        let needs = recipe
            .questions
            .iter()
            .flat_map(|question| {
                let of_choices = question.choices.iter().map(|choice| choice.needs);
                of_choices.chain([question.needs])
            })
            .flatten()
            .chain(recipe.needs);

        for need in needs {
            names.push(json!(format!("no-{need}")));

            if need.names_a_part() {
                names.push(json!(format!("unknown-{need}")));
            }
        }
    }

    names.extend(
        [
            Problem::Empty,
            Problem::SeveralLines,
            Problem::NotANumber,
            Problem::OutOfRange,
            Problem::NotAPath,
            Problem::NotAPublicKey,
            Problem::PrivateKey,
            Problem::NotADomain,
            Problem::NotAnEmail,
            Problem::NotAWord,
            Problem::NotATime,
            Problem::ReadableByAll,
            Problem::NoSuchSecret,
        ]
        .map(|problem| serde_json::to_value(problem).unwrap()),
    );

    for name in names {
        let name = name.as_str().unwrap();
        assert!(known.contains(name), "words.js has no text for {name}");
    }
}
