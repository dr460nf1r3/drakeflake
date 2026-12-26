use std::collections::BTreeMap;

use drakeflake_hardware::Cpu;
use drakeflake_render::PackageAttr;

use super::{BATTERY, find};
use crate::recipe::{Choices, HOME, Kind, NO, Need, Question, QuestionKind, Recipe, SYSTEM, YES};
use crate::world::World;

/// Why an answer or a whole recipe is not offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    Option(String),
    Package(PackageAttr),
    NoBattery,
    /// The configuration is not the one of this computer.
    UnknownBattery,
    NotIntel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice<'a> {
    pub value: &'a str,
    pub text: &'a str,
    pub hint: &'a str,
    pub missing: Option<Missing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked<'a> {
    pub question: &'a Question,
    pub answer: String,
    pub choices: Vec<Choice<'a>>,
    /// "Yes" is suggested because of this computer.
    pub detected: bool,
}

pub fn ask<'a>(
    recipe: &Recipe,
    question: &'a Question,
    world: &World<'_>,
    choices: &Choices,
    answers: &BTreeMap<&str, String>,
) -> Result<Asked<'a>, Option<Missing>> {
    let offered: Vec<Choice<'a>> = offers(question, world)
        .into_iter()
        .map(|(value, text, hint)| {
            let mut answers = answers.clone();
            answers.insert(&question.id, value.to_owned());

            let needed = question
                .needs
                .filter(|_| value == YES)
                .and_then(|need| unmet(need, world));

            Choice {
                value,
                text,
                hint,
                missing: needed.or_else(|| lacks(recipe, world, &answers, Some(question))),
            }
        })
        .collect();

    // Without facts nothing is unmet, but nothing was found either.
    let detected = question.suggest
        && world.facts.is_some()
        && question
            .needs
            .is_some_and(|need| unmet(need, world).is_none());

    let open = |value: &str| {
        offered
            .iter()
            .any(|choice| choice.value == value && choice.missing.is_none())
    };

    let answer = choices
        .answers
        .get(&question.id)
        .map(String::as_str)
        .into_iter()
        .chain(detected.then_some(YES))
        .chain([question.default.as_str()])
        .find(|value| open(value))
        .or_else(|| {
            let first = offered.iter().find(|choice| choice.missing.is_none())?;
            Some(first.value)
        })
        .map(str::to_owned);

    match answer {
        Some(answer) => Ok(Asked {
            question,
            detected: detected && answer == YES,
            answer,
            choices: offered,
        }),
        None => Err(offered.into_iter().find_map(|choice| choice.missing)),
    }
}

fn offers<'a>(question: &'a Question, world: &World<'_>) -> Vec<(&'a str, &'a str, &'a str)> {
    match question.kind {
        QuestionKind::Choice => question
            .choices
            .iter()
            .map(|choice| (&*choice.value, &*choice.text, &*choice.hint))
            .collect(),
        QuestionKind::Switch => vec![(NO, "", ""), (YES, "", "")],
        QuestionKind::Who => match (world.kind, world.home) {
            (Kind::Home, _) => vec![(HOME, "", "")],
            (Kind::Nixos, None) => vec![(SYSTEM, "", "")],
            (Kind::Nixos, Some(_)) => vec![(SYSTEM, "", ""), (HOME, "", "")],
        },
    }
}

fn unmet(need: Need, world: &World<'_>) -> Option<Missing> {
    match need {
        Need::Battery => world
            .batteries()
            .map_or(Some(Missing::UnknownBattery), |names| {
                names.is_empty().then_some(Missing::NoBattery)
            }),
        Need::Intel => {
            let cpu = world.facts?.machine.cpu;
            (cpu != Some(Cpu::Intel)).then_some(Missing::NotIntel)
        }
    }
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

    let mut settings = recipe
        .settings
        .iter()
        .filter(|setting| blamed(&setting.when) && setting.when.fits(answers));

    let mut packages = recipe
        .packages
        .iter()
        .filter(|package| blamed(&package.when) && package.when.fits(answers));

    settings
        .find_map(|setting| {
            let name = setting.options.first()?;
            find(setting, world, "BAT0")
                .is_none()
                .then(|| Missing::Option(name.replace(BATTERY, "BAT0")))
        })
        .or_else(|| {
            packages
                .find(|package| !world.packages.contains(&package.attr))
                .map(|package| Missing::Package(package.attr.clone()))
        })
}
