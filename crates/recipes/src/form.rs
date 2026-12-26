//! The questions of a recipe as the loaded configuration allows them, and what the answers ask for.

mod ask;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use ask::{Asked, Choice, Missing};
use ask::{ask, lacks};
use drakeflake_render::{OptionName, PackageAttr, UserName, render_attr_name};

use crate::GROUPS;
use crate::recipe::{Choices, Package, Recipe, Setting, Step};
use crate::world::{Known, World};

const BATTERY: &str = "{battery}";

/// One setting that the answers ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub known: Known,
    pub input: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedPackage {
    pub attr: PackageAttr,
    /// The user of Home Manager who gets it, on NixOS.
    pub home: Option<UserName>,
}

/// An option that cannot be on together with what the answers ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rival {
    pub known: Known,
    /// What both of them do. Empty when only this recipe rules it out.
    pub title: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form<'a> {
    pub recipe: &'a Recipe,
    /// Why nothing of the recipe works here.
    pub off: Option<Missing>,
    pub questions: Vec<Asked<'a>>,
    pub settings: Vec<Wanted>,
    pub packages: Vec<WantedPackage>,
    pub rivals: Vec<Rival>,
    pub notes: Vec<&'a str>,
    pub steps: Vec<&'a Step>,
    /// Groups the user joins, with the ones that give root rights.
    pub groups: Vec<(&'a str, bool)>,
    pub user: Option<UserName>,
}

impl<'a> Form<'a> {
    #[must_use = "the form is only computed"]
    pub fn new(recipe: &'a Recipe, world: &World<'_>, choices: &Choices) -> Self {
        let mut off = lacks(recipe, world, &BTreeMap::new(), None);
        let mut answers: BTreeMap<&str, String> = BTreeMap::new();
        let mut questions = Vec::new();

        for question in &recipe.questions {
            if !question.when.fits(&answers) {
                continue;
            }

            match ask(recipe, question, world, choices, &answers) {
                Ok(asked) => {
                    answers.insert(&question.id, asked.answer.clone());

                    if asked.choices.len() > 1 {
                        questions.push(asked);
                    }
                }
                Err(missing) => off = off.or(missing),
            }
        }

        let mut form = Self {
            recipe,
            off,
            questions,
            settings: recipe
                .settings
                .iter()
                .filter(|setting| setting.when.fits(&answers))
                .flat_map(|setting| wanted(setting, world))
                .collect(),
            packages: recipe
                .packages
                .iter()
                .filter(|package| package.when.fits(&answers))
                .map(|package| WantedPackage {
                    attr: package.attr.clone(),
                    home: owner(package, world),
                })
                .collect(),
            rivals: Vec::new(),
            notes: recipe
                .notes
                .iter()
                .filter(|note| note.when.fits(&answers))
                .map(|note| note.text.as_str())
                .collect(),
            steps: recipe
                .steps
                .iter()
                .filter(|step| step.when.fits(&answers))
                .collect(),
            groups: recipe
                .groups
                .iter()
                .filter(|group| group.when.fits(&answers))
                .map(|group| (group.name.as_str(), group.root))
                .collect(),
            user: None,
        };

        form.rivals = form.find_rivals(world, &answers);
        form.join_groups(world, choices);
        form
    }

    /// The groups need a user, and the page has to ask for one.
    #[must_use = "only looks at the form"]
    pub const fn lacks_user(&self) -> bool {
        !self.groups.is_empty() && self.user.is_none()
    }

    fn join_groups(&mut self, world: &World<'_>, choices: &Choices) {
        if self.groups.is_empty() {
            return;
        }

        self.user = match world.users {
            [only] => Some(only.clone()),
            users => choices.user.clone().filter(|user| users.contains(user)),
        };

        let Some(name) = self.user.as_ref().map(groups_of) else {
            return;
        };

        match world.known(&name, false) {
            Some(known) => {
                let names: Vec<&str> = self.groups.iter().map(|(group, _)| *group).collect();

                self.settings.push(Wanted {
                    known,
                    input: names.join("\n"),
                });
            }
            None => self.off = self.off.take().or(Some(Missing::Option(name))),
        }
    }

    fn find_rivals(&self, world: &World<'_>, answers: &BTreeMap<&str, String>) -> Vec<Rival> {
        let turned_on = |option: &OptionName| {
            self.settings
                .iter()
                .any(|wanted| wanted.known.option == *option && wanted.input == "true")
        };

        let shared = GROUPS
            .iter()
            .filter(|group| group.options.iter().any(turned_on))
            .flat_map(|group| {
                let title = group.title.as_str();
                group.options.iter().map(move |option| (option, title))
            });

        let own = self
            .recipe
            .excludes
            .iter()
            .filter(|exclude| exclude.when.fits(answers))
            .map(|exclude| (&exclude.option, ""));

        shared
            .chain(own)
            .filter(|(option, _)| !turned_on(option))
            .filter_map(|(option, title)| {
                let known = world.known(option.as_str(), false)?;
                Some(Rival { known, title })
            })
            .collect()
    }
}

/// Every option that some answer of the recipe asks about.
#[must_use = "the names are only collected"]
pub fn reads(recipe: &Recipe, world: &World<'_>) -> Vec<OptionName> {
    let settings = recipe.settings.iter().flat_map(|setting| {
        setting
            .options
            .iter()
            .map(|option| world.known(&option.replace(BATTERY, "BAT0"), setting.home))
    });

    let rivals = GROUPS
        .iter()
        .filter(|group| {
            let mut options = recipe.settings.iter().flat_map(|setting| &setting.options);
            options.any(|option| group.options.iter().any(|member| member == option))
        })
        .flat_map(|group| &group.options)
        .chain(recipe.excludes.iter().map(|exclude| &exclude.option))
        .map(|option| world.known(option.as_str(), false));

    let users = if recipe.groups.is_empty() {
        &[]
    } else {
        world.users
    };

    let mut names: Vec<OptionName> = settings
        .chain(rivals)
        .chain(
            users
                .iter()
                .map(|user| world.known(&groups_of(user), false)),
        )
        .flatten()
        .map(|known| known.read)
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

fn find(setting: &Setting, world: &World<'_>, battery: &str) -> Option<Known> {
    setting
        .options
        .iter()
        .find_map(|option| world.known(&option.replace(BATTERY, battery), setting.home))
}

/// One for each battery when the name has a place for it.
fn wanted(setting: &Setting, world: &World<'_>) -> Vec<Wanted> {
    let batteries = setting
        .options
        .iter()
        .any(|name| name.contains(BATTERY))
        .then(|| world.batteries().unwrap_or_default());

    batteries
        .unwrap_or_else(|| vec![""])
        .into_iter()
        .filter_map(|battery| find(setting, world, battery))
        .map(|known| Wanted {
            known,
            input: setting.input.clone(),
        })
        .collect()
}

fn owner(package: &Package, world: &World<'_>) -> Option<UserName> {
    let (user, _) = world.home.filter(|_| package.home)?;
    Some(user.clone())
}

fn groups_of(user: &UserName) -> String {
    format!(
        "users.users.{}.extraGroups",
        render_attr_name(user.as_str())
    )
}
