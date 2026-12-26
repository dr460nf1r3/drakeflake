//! What every recipe of the app has to keep to.

use std::collections::{BTreeMap, BTreeSet};

use super::{Fixture, choices};
use crate::form::{answer_in, holes};
use crate::recipe::{HOME, KIND, Need, Question, QuestionKind, Recipe, SYSTEM, When, YES};
use crate::{FILES, Form, GROUPS, Kind, recipes};

fn question<'a>(recipe: &'a Recipe, id: &str) -> &'a Question {
    recipe
        .questions
        .iter()
        .find(|question| question.id == id)
        .unwrap_or_else(|| panic!("{} has no question {id}", recipe.id))
}

/// Of a typed question, the example and nothing.
fn answers_of(recipe: &Recipe, id: &str) -> Vec<String> {
    if id == KIND {
        return [Kind::Nixos, Kind::Darwin, Kind::Home]
            .map(|kind| kind.name().to_owned())
            .into();
    }

    let question = question(recipe, id);

    match question.kind {
        QuestionKind::Choice => question
            .choices
            .iter()
            .map(|choice| choice.value.clone())
            .collect(),
        QuestionKind::Switch => vec!["no".to_owned(), YES.to_owned()],
        QuestionKind::Who => vec![SYSTEM.to_owned(), HOME.to_owned()],
        QuestionKind::Text | QuestionKind::Number | QuestionKind::List | QuestionKind::Secret => {
            vec![question.example.clone(), String::new()]
        }
    }
}

fn conditions(recipe: &Recipe) -> impl Iterator<Item = &When> {
    let questions = recipe.questions.iter().map(|part| &part.when);
    let settings = recipe.settings.iter().map(|part| &part.when);
    let packages = recipe.packages.iter().map(|part| &part.when);
    let groups = recipe.groups.iter().map(|part| &part.when);
    let excludes = recipe.excludes.iter().map(|part| &part.when);
    let notes = recipe.notes.iter().map(|part| &part.when);
    let steps = recipe.steps.iter().map(|part| &part.when);
    let refusals = recipe.refusals.iter().map(|part| &part.when);
    let unfree = recipe.unfree.iter().map(|part| &part.when);

    questions
        .chain(settings)
        .chain(packages)
        .chain(groups)
        .chain(excludes)
        .chain(notes)
        .chain(steps)
        .chain(refusals)
        .chain(unfree)
}

/// Every way to answer the questions of a page, which skips those whose condition does not fit.
fn combinations(recipe: &Recipe) -> Vec<Vec<(&str, String)>> {
    recipe.questions.iter().fold(vec![vec![]], |all, question| {
        let answers = answers_of(recipe, &question.id);

        all.into_iter()
            .flat_map(|given: Vec<(&str, String)>| {
                let known = core::iter::once((KIND, Kind::Nixos.name().to_owned()))
                    .chain(given.iter().cloned())
                    .collect();

                if !question.when.fits(&known) {
                    return vec![given];
                }

                answers
                    .iter()
                    .map(|answer| {
                        let mut given = given.clone();
                        given.push((question.id.as_str(), answer.clone()));
                        given
                    })
                    .collect()
            })
            .collect()
    })
}

#[test]
fn every_file_of_the_folder_is_a_recipe() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/data");
    let mut expected = BTreeSet::new();

    for entry in std::fs::read_dir(folder).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        expected.insert(name.strip_suffix(".toml").unwrap().to_owned());
    }

    assert!(expected.remove("conflicts"));

    for (name, text) in FILES {
        let recipe = crate::recipe::parse(text).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(recipe.id, *name);
    }

    let ids: BTreeSet<String> = recipes().iter().map(|recipe| recipe.id.clone()).collect();
    assert_eq!(ids, expected);
    assert!(GROUPS.iter().all(|group| group.options.len() > 1));
}

#[test]
fn a_goal_is_named_once() {
    let titles: BTreeSet<&str> = recipes().iter().map(|recipe| &*recipe.title).collect();
    assert_eq!(titles.len(), recipes().len());
}

#[test]
fn a_setting_is_typed_or_an_expression() {
    for recipe in recipes() {
        for setting in &recipe.settings {
            assert!(
                setting.input.is_some() != setting.nix.is_some(),
                "{}: {:?}",
                recipe.id,
                setting.options
            );

            assert!(
                setting
                    .from
                    .as_ref()
                    .is_none_or(|from| recipe.inputs.iter().any(|input| input.id == *from))
            );
        }
    }
}

#[test]
fn placeholders_name_questions() {
    for recipe in recipes() {
        let settings = recipe.settings.iter().flat_map(|setting| {
            setting
                .options
                .iter()
                .chain(&setting.input)
                .chain(&setting.nix)
        });

        let steps = recipe
            .steps
            .iter()
            .flat_map(|step| [&step.command, &step.line]);

        for id in settings
            .chain(steps)
            .flat_map(|text| holes(text))
            .filter_map(answer_in)
        {
            question(recipe, id);
        }
    }
}

#[test]
fn a_secret_fills_a_whole_value() {
    for recipe in recipes() {
        for setting in &recipe.settings {
            let input = setting.input.as_deref().unwrap_or_default();

            for id in holes(input).filter_map(answer_in) {
                assert!(
                    question(recipe, id).kind != QuestionKind::Secret
                        || input == format!("{{answer.{id}}}"),
                    "{}: {input}",
                    recipe.id
                );
            }
        }
    }
}

#[test]
fn an_example_is_an_answer() {
    for recipe in recipes() {
        for question in recipe
            .questions
            .iter()
            .filter(|asked| asked.kind.is_typed())
        {
            let fixture = Fixture::nixos();
            let problem = crate::form::problem(question, &question.example, &fixture.world());

            assert!(
                !question.example.is_empty(),
                "{} {}",
                recipe.id,
                question.id
            );
            assert_eq!(problem, None, "{} {}", recipe.id, question.id);
        }
    }
}

#[test]
fn conditions_name_answers_that_exist() {
    for recipe in recipes() {
        for when in conditions(recipe) {
            for (question, wanted) in when.pairs() {
                assert!(
                    answers_of(recipe, question).contains(wanted),
                    "{}: {question} cannot be {wanted}",
                    recipe.id
                );
            }
        }

        for question in &recipe.questions {
            assert!(
                question.default.is_empty()
                    || question.kind.is_typed()
                    || answers_of(recipe, &question.id).contains(&question.default)
            );
        }
    }
}

#[test]
fn what_goes_into_a_home_depends_on_the_answer() {
    for recipe in recipes() {
        let homes = recipe
            .settings
            .iter()
            .filter(|setting| setting.home)
            .map(|setting| &setting.when)
            .chain(
                recipe
                    .packages
                    .iter()
                    .filter(|package| package.home)
                    .map(|package| &package.when),
            );

        for when in homes {
            assert!(
                recipe.kinds == [Kind::Home] || when.pairs().any(|(_, answer)| answer == HOME),
                "{}",
                recipe.id
            );
        }
    }
}

#[test]
fn no_way_to_answer_gives_an_option_two_values() {
    let machine = Fixture::nixos()
        .on(Some(drakeflake_hardware::Cpu::Intel), &["BAT0", "BAT1"])
        .with_graphics(&[(0x8086, 0), (0x10de, 1)]);

    for recipe in recipes() {
        // Without facts, only what names a part of the computer is missing.
        let fixture = Fixture {
            facts: machine
                .facts
                .clone()
                .filter(|_| recipe.needs.is_none_or(Need::names_a_part)),
            ..Fixture::nixos()
        };

        for given in combinations(recipe) {
            let given: Vec<(&str, &str)> = given
                .iter()
                .map(|(question, answer)| (*question, answer.as_str()))
                .collect();

            let form = Form::new(recipe, &fixture.world(), &choices(&given));
            let mut values = BTreeMap::new();

            assert_eq!(form.off, None, "{} {given:?}", recipe.id);

            for wanted in &form.settings {
                let name = wanted.known.option.as_str();
                let value = (wanted.input.as_str(), wanted.mode);

                assert_eq!(
                    values.insert(name, value),
                    None,
                    "{} {given:?}: {name}",
                    recipe.id
                );
            }
        }
    }
}

#[test]
fn a_recipe_of_a_home_works_without_nixos() {
    let fixture = Fixture::home();

    for recipe in recipes()
        .iter()
        .filter(|recipe| recipe.kinds.contains(&Kind::Home))
    {
        assert_eq!(fixture.form(recipe, &[]).off, None, "{}", recipe.id);
    }
}
