//! What every recipe of the app has to keep to.

use std::collections::BTreeSet;

use super::{Fixture, choices};
use crate::recipe::{HOME, QuestionKind, Recipe, SYSTEM, When, YES};
use crate::{FILES, Form, GROUPS, Kind, recipes};

fn answers_of(recipe: &Recipe, id: &str) -> Vec<String> {
    let question = recipe
        .questions
        .iter()
        .find(|question| question.id == id)
        .unwrap_or_else(|| panic!("{} has no question {id}", recipe.id));

    match question.kind {
        QuestionKind::Choice => question
            .choices
            .iter()
            .map(|choice| choice.value.clone())
            .collect(),
        QuestionKind::Switch => vec!["no".to_owned(), YES.to_owned()],
        QuestionKind::Who => vec![SYSTEM.to_owned(), HOME.to_owned()],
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

    questions
        .chain(settings)
        .chain(packages)
        .chain(groups)
        .chain(excludes)
        .chain(notes)
        .chain(steps)
}

/// Every way to answer the questions, also the ones that a page would not ask.
fn combinations(recipe: &Recipe) -> Vec<Vec<(&str, String)>> {
    recipe.questions.iter().fold(vec![vec![]], |all, question| {
        let answers = answers_of(recipe, &question.id);

        all.into_iter()
            .flat_map(|given| {
                answers.iter().map(move |answer| {
                    let mut given = given.clone();
                    given.push((question.id.as_str(), answer.clone()));
                    given
                })
            })
            .collect()
    })
}

#[test]
fn every_file_is_read() {
    for text in FILES {
        crate::recipe::parse(text).unwrap();
    }

    let ids: BTreeSet<&str> = recipes().iter().map(|recipe| recipe.id.as_str()).collect();
    assert_eq!(ids.len(), FILES.len());
    assert!(GROUPS.iter().all(|group| group.options.len() > 1));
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
                when.pairs().any(|(_, answer)| answer == HOME),
                "{}",
                recipe.id
            );
        }
    }
}

#[test]
fn no_way_to_answer_gives_an_option_two_values() {
    let fixture = Fixture::nixos().on(Some(drakeflake_hardware::Cpu::Intel), &["BAT0", "BAT1"]);

    for recipe in recipes() {
        for given in combinations(recipe) {
            let given: Vec<(&str, &str)> = given
                .iter()
                .map(|(question, answer)| (*question, answer.as_str()))
                .collect();

            let form = Form::new(recipe, &fixture.world(), &choices(&given));
            let names: BTreeSet<&str> = form
                .settings
                .iter()
                .map(|wanted| wanted.known.option.as_str())
                .collect();

            assert_eq!(form.off, None, "{} {given:?}", recipe.id);
            assert_eq!(names.len(), form.settings.len(), "{} {given:?}", recipe.id);

            for wanted in &form.settings {
                let ty = wanted.known.type_name.as_str().into();
                drakeflake_validate::parse_input(&ty, &wanted.input).unwrap();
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
