//! The questions of a recipe as the loaded configuration allows them, and what the answers ask for.

mod ask;
mod check;
mod fill;
mod read;
mod rivals;
mod settings;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use ask::{Asked, Choice, Missing};
use ask::{ask, is_known, lacks, unmet};
pub use check::Problem;
#[cfg(test)]
pub use check::problem;
use drakeflake_render::{PackageAttr, UserName, render_attr_name};
use drakeflake_state::InputMode;
use fill::{Fill, Place, names_a_user};
#[cfg(test)]
pub use fill::{answer_in, holes};
use read::probe;
pub use read::reads;

use crate::recipe::{
    Choices, Effect, Input, KIND, Kind, Package, Recipe, Refuse, Setting, Step, When,
};
use crate::world::{Known, World};

/// One setting that the answers ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub known: Known,
    pub input: String,
    pub mode: InputMode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedPackage {
    pub attr: PackageAttr,
    /// The user of Home Manager who gets it, on NixOS and nix-darwin.
    pub home: Option<UserName>,
}

/// An option that cannot be on together with what the answers ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rival {
    pub known: Known,
    /// What both of them do. Empty when only this recipe rules it out.
    pub title: &'static str,
}

/// A step with the answers in its command and its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo<'a> {
    pub step: &'a Step,
    pub command: String,
    pub line: String,
}

/// Answers that do harm unless one of `unless` has a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal<'a> {
    pub text: &'a str,
    pub unless: Vec<Known>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form<'a> {
    pub recipe: &'a Recipe,
    /// Why nothing of the recipe works here.
    pub off: Option<Missing>,
    pub questions: Vec<Asked<'a>>,
    pub settings: Vec<Wanted>,
    pub packages: Vec<WantedPackage>,
    /// Flakes that have to become inputs first.
    pub inputs: Vec<&'a Input>,
    pub unfree: Vec<&'a PackageAttr>,
    pub rivals: Vec<Rival>,
    pub refusals: Vec<Refusal<'a>>,
    pub notes: Vec<&'a str>,
    pub steps: Vec<Todo<'a>>,
    /// Groups the user joins, with the ones that give root rights.
    pub groups: Vec<(&'a str, bool)>,
    pub effect: Option<Effect>,
    pub user: Option<UserName>,
    /// Some part is for one user, so the page has to ask for whom.
    pub needs_user: bool,
}

type Answers<'a> = BTreeMap<&'a str, String>;

impl<'a> Form<'a> {
    #[must_use = "the form is only computed"]
    pub fn new(recipe: &'a Recipe, world: &World<'_>, choices: &Choices) -> Self {
        let user = match world.users {
            [only] => Some(only.clone()),
            users => choices.user.clone().filter(|user| users.contains(user)),
        };

        let person = world.person(user.as_ref());
        let mut form = Self {
            user,
            ..Self::empty(recipe)
        };

        let answers = form.ask_all(world, choices, &person);
        let fill = Fill::new(recipe, world, &answers, &person);

        form.collect(&fill);
        form.add_settings(&fill);
        form.join_groups(world);
        form.rivals = rivals::find(&form, world, &answers);
        form
    }

    const fn empty(recipe: &'a Recipe) -> Self {
        Self {
            recipe,
            off: None,
            questions: Vec::new(),
            settings: Vec::new(),
            packages: Vec::new(),
            inputs: Vec::new(),
            unfree: Vec::new(),
            rivals: Vec::new(),
            refusals: Vec::new(),
            notes: Vec::new(),
            steps: Vec::new(),
            groups: Vec::new(),
            effect: recipe.effect,
            user: None,
            needs_user: false,
        }
    }

    fn ask_all(
        &mut self,
        world: &World<'_>,
        choices: &Choices,
        person: &(Option<String>, Option<String>),
    ) -> Answers<'a> {
        let recipe = self.recipe;
        let mut answers = BTreeMap::from([(KIND, world.kind.name().to_owned())]);

        self.off = recipe
            .needs
            .and_then(|need| unmet(need, world))
            .or_else(|| lacks(recipe, world, &answers, None));

        for question in &recipe.questions {
            if !question.when.fits(&answers) {
                continue;
            }

            let fill = Fill::new(recipe, world, &answers, person);

            match ask(recipe, question, &fill, choices) {
                Ok(asked) => {
                    let usable = asked.problem.is_none().then(|| asked.answer.clone());
                    answers.insert(&question.id, usable.unwrap_or_default());

                    if asked.is_open() {
                        self.questions.push(asked);
                    }
                }
                Err(missing) => self.off = self.off.take().or(missing),
            }
        }

        answers
    }

    /// Everything but the settings that the answers ask for.
    fn collect(&mut self, fill: &Fill<'_>) {
        let recipe = self.recipe;
        let answers = fill.answers;

        self.packages = fitting(&recipe.packages, answers, |package| &package.when)
            .map(|package| WantedPackage {
                attr: package.attr.clone(),
                home: owner(package, fill.world),
            })
            .collect();

        self.unfree = fitting(&recipe.unfree, answers, |unfree| &unfree.when)
            .map(|unfree| &unfree.attr)
            .collect();

        self.refusals = fitting(&recipe.refusals, answers, |refusal| &refusal.when)
            .map(|refusal| refused(refusal, fill))
            .collect();

        self.notes = fitting(&recipe.notes, answers, |note| &note.when)
            .map(|note| note.text.as_str())
            .collect();

        self.steps = fitting(&recipe.steps, answers, |step| &step.when)
            .filter_map(|step| {
                Some(Todo {
                    step,
                    command: fill.text(&step.command, Place::Shell)?,
                    line: fill.text(&step.line, Place::Nix)?,
                })
            })
            .collect();

        self.groups = fitting(&recipe.groups, answers, |group| &group.when)
            .map(|group| (group.name.as_str(), group.root))
            .collect();

        if !self.groups.is_empty() {
            self.needs_user = true;
            self.effect = self.effect.max(Some(Effect::Login));
        }
    }

    fn add_settings(&mut self, fill: &Fill<'_>) {
        let recipe = self.recipe;
        let world = fill.world;

        // The parts for a home belong to the user of that home.
        let owner = world.home.map(|(user, _)| user).or(self.user.as_ref());
        let (name, folder) = world.person(owner);
        let of_home = Fill {
            person: (name.as_deref(), folder.as_deref()),
            ..*fill
        };

        for setting in fitting(&recipe.settings, fill.answers, |setting| &setting.when) {
            self.needs_user |= is_personal(setting, world);

            let input = recipe
                .inputs
                .iter()
                .find(|input| setting.from.as_ref() == Some(&input.id));

            if let Some(input) = input
                && !is_known(setting, world)
                && !self.inputs.contains(&input)
            {
                self.inputs.push(input);
            }

            self.add(setting, if setting.home { &of_home } else { fill });
        }
    }

    #[must_use = "only looks at the form"]
    pub const fn lacks_user(&self) -> bool {
        self.needs_user && self.user.is_none()
    }

    /// Every question has an answer that can be used.
    #[must_use = "only looks at the form"]
    pub fn is_answered(&self) -> bool {
        self.questions.iter().all(|asked| asked.problem.is_none())
    }

    fn join_groups(&mut self, world: &World<'_>) {
        let Some(name) = self
            .user
            .as_ref()
            .filter(|_| !self.groups.is_empty())
            .map(groups_of)
        else {
            return;
        };

        match world.known(&name, false) {
            Some(known) => {
                let names: Vec<&str> = self.groups.iter().map(|(group, _)| *group).collect();

                self.want(Wanted {
                    known,
                    input: names.join("\n"),
                    mode: InputMode::Typed,
                });
            }
            None => self.off = self.off.take().or(Some(Missing::Option(name))),
        }
    }
}

fn refused<'a>(refusal: &'a Refuse, fill: &Fill<'_>) -> Refusal<'a> {
    Refusal {
        text: &refusal.text,
        unless: refusal
            .unless
            .iter()
            .filter_map(|option| {
                let name = fill.text(option, Place::Name)?;
                fill.world.known(&name, false)
            })
            .collect(),
    }
}

fn fitting<'a, T>(
    all: &'a [T],
    answers: &Answers<'_>,
    when: impl Fn(&T) -> &When,
) -> impl Iterator<Item = &'a T> {
    all.iter().filter(move |part| when(part).fits(answers))
}

/// It names a user, and which one is not known from the configuration.
fn is_personal(setting: &Setting, world: &World<'_>) -> bool {
    let texts = setting
        .options
        .iter()
        .chain(&setting.input)
        .chain(&setting.nix);

    !setting.home && world.kind != Kind::Home && texts.into_iter().any(|text| names_a_user(text))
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
