use std::borrow::Cow;
use std::collections::BTreeMap;

use drakeflake_render::PackageAttr;

use super::check::{Problem, SOPS, problem, tidy};
use super::fill::{Fill, Place};
use super::probe;
use crate::recipe::{
    Choices, HOME, Kind, NO, Need, Question, QuestionKind, Recipe, SYSTEM, Setting, YES,
};
use crate::world::World;

/// Why an answer or a whole recipe is not offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    Option(String),
    Package(PackageAttr),
    /// This computer does not have it.
    Hardware(Need),
    /// The configuration is not the one of this computer.
    Unknown(Need),
}

/// An answer to pick, or a suggestion for a typed one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice<'a> {
    pub value: Cow<'a, str>,
    pub text: &'a str,
    pub hint: &'a str,
    pub missing: Option<Missing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked<'a> {
    pub question: &'a Question,
    pub answer: String,
    pub choices: Vec<Choice<'a>>,
    /// The answer is suggested because of this computer.
    pub detected: bool,
    /// Why a typed answer cannot be used.
    pub problem: Option<Problem>,
}

/// Its value, its text, its hint and what it needs.
type Offer<'a> = (&'a str, &'a str, &'a str, Option<Need>);

impl Asked<'_> {
    /// Without a choice to make there is nothing to show.
    #[must_use = "only looks at the choices"]
    pub const fn is_open(&self) -> bool {
        self.question.kind.is_typed() || self.choices.len() > 1
    }
}

pub fn ask<'a>(
    recipe: &Recipe,
    question: &'a Question,
    fill: &Fill<'_>,
    choices: &Choices,
) -> Result<Asked<'a>, Option<Missing>> {
    let given = choices.answers.get(&question.id).map(String::as_str);

    if question.kind.is_typed() {
        Ok(typed(question, fill, given))
    } else {
        pick(recipe, question, fill, given)
    }
}

fn typed<'a>(question: &'a Question, fill: &Fill<'_>, given: Option<&str>) -> Asked<'a> {
    let world = fill.world;

    let answer = given.map_or_else(
        || {
            fill.text(&question.default, Place::Typed)
                .unwrap_or_default()
        },
        |given| tidy(question.kind, given),
    );

    let suggestions = question.choices.iter().map(|choice| Choice {
        value: Cow::Borrowed(choice.value.as_str()),
        text: &choice.text,
        hint: &choice.hint,
        missing: None,
    });

    let secrets = world
        .secrets
        .iter()
        .filter(|_| question.kind == QuestionKind::Secret)
        .map(|name| Choice {
            value: Cow::Owned(format!("{SOPS}{name}")),
            text: "",
            hint: "",
            missing: None,
        });

    Asked {
        question,
        problem: problem(question, &answer, world),
        choices: suggestions.chain(secrets).collect(),
        detected: false,
        answer,
    }
}

fn pick<'a>(
    recipe: &Recipe,
    question: &'a Question,
    fill: &Fill<'_>,
    given: Option<&str>,
) -> Result<Asked<'a>, Option<Missing>> {
    let world = fill.world;

    let offered: Vec<Choice<'a>> = offers(question, world)
        .into_iter()
        .map(|(value, text, hint, need)| {
            let mut answers = fill.answers.clone();
            answers.insert(&question.id, value.to_owned());

            Choice {
                missing: need
                    .and_then(|need| unmet(need, world))
                    .or_else(|| lacks(recipe, world, &answers, Some(question))),
                value: Cow::Borrowed(value),
                text,
                hint,
            }
        })
        .collect();

    let found = detect(question, world);

    let open = |value: &str| {
        offered
            .iter()
            .find(|choice| choice.value == value && choice.missing.is_none())
    };

    let answer = [given, found, Some(&question.default)]
        .into_iter()
        .flatten()
        .find_map(open)
        .or_else(|| offered.iter().find(|choice| choice.missing.is_none()))
        .map(|choice| choice.value.clone().into_owned());

    match answer {
        Some(answer) => Ok(Asked {
            question,
            detected: found == Some(&answer),
            answer,
            choices: offered,
            problem: None,
        }),
        None => Err(offered.into_iter().find_map(|choice| choice.missing)),
    }
}

/// The answer that this computer or its configuration speaks for.
fn detect<'a>(question: &'a Question, world: &World<'_>) -> Option<&'a str> {
    // Without facts nothing is unmet, but nothing was found either.
    let has = |need: Option<Need>| {
        need.zip(world.facts)
            .is_some_and(|(need, facts)| need.is_met(facts))
    };

    if question.suggest && has(question.needs) {
        return Some(YES);
    }

    question
        .choices
        .iter()
        .find(|choice| {
            has(choice.suggest) || choice.on.as_deref().is_some_and(|on| world.is_on(on))
        })
        .map(|choice| choice.value.as_str())
}

fn offers<'a>(question: &'a Question, world: &World<'_>) -> Vec<Offer<'a>> {
    let plain = |value| (value, "", "", None);

    match question.kind {
        QuestionKind::Switch => vec![plain(NO), (YES, "", "", question.needs)],
        QuestionKind::Who => match (world.kind, world.home) {
            (Kind::Home, _) => vec![plain(HOME)],
            (Kind::Nixos | Kind::Darwin, None) => vec![plain(SYSTEM)],
            (Kind::Nixos | Kind::Darwin, Some(_)) => vec![plain(SYSTEM), plain(HOME)],
        },
        QuestionKind::Choice
        | QuestionKind::Text
        | QuestionKind::Number
        | QuestionKind::List
        | QuestionKind::Secret => question
            .choices
            .iter()
            .map(|choice| (&*choice.value, &*choice.text, &*choice.hint, choice.needs))
            .collect(),
    }
}

pub fn unmet(need: Need, world: &World<'_>) -> Option<Missing> {
    world.facts.map_or_else(
        || need.names_a_part().then_some(Missing::Unknown(need)),
        |facts| (!need.is_met(facts)).then_some(Missing::Hardware(need)),
    )
}

/// The first thing that the parts need and this configuration does not have. `cause` is the question
/// that takes the blame, and without one only the parts that every answer needs count.
pub fn lacks(
    recipe: &Recipe,
    world: &World<'_>,
    answers: &BTreeMap<&str, String>,
    cause: Option<&Question>,
) -> Option<Missing> {
    let blamed = |when| recipe.cause(when) == cause;

    let mut settings = recipe.settings.iter().filter(|setting| {
        setting.from.is_none() && blamed(&setting.when) && setting.when.fits(answers)
    });

    let mut packages = recipe
        .packages
        .iter()
        .filter(|package| blamed(&package.when) && package.when.fits(answers));

    settings
        .find_map(|setting| {
            let name = setting.options.first()?;
            (!is_known(setting, world)).then(|| Missing::Option(probe(name)))
        })
        .or_else(|| {
            packages
                // The index has no packages of nested sets.
                .find(|package| {
                    !package.attr.as_str().contains('.') && !world.packages.contains(&package.attr)
                })
                .map(|package| Missing::Package(package.attr.clone()))
        })
}

pub fn is_known(setting: &Setting, world: &World<'_>) -> bool {
    setting
        .options
        .iter()
        .any(|option| world.known(&probe(option), setting.home).is_some())
}
