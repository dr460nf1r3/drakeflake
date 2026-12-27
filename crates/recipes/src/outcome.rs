//! What staging the answers would change, compared with the loaded configuration and the plan.

mod bundle;
mod now;
mod release;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashSet};

use bundle::packages;
pub use bundle::{Bundle, PackageMove};
use drakeflake_render::{OptionName, PackageAttr};
use drakeflake_state::{InputMode, ManagedOption, ManagedState};
use drakeflake_validate::{ValueShape, value_shape};
use now::{Now, has_value, now};
use release::{packages_of, release};
use serde::Serialize;
use serde_json::Value;

use crate::form::{Form, Wanted, WantedPackage};
use crate::items::{join, separator};
use crate::memory::{Memory, Record, Used, UsedPackage};
use crate::recipe::Choices;

/// What is set now.
#[derive(Debug, Clone, Copy)]
pub struct Config<'a> {
    /// As evaluated, so without the staged changes.
    pub values: &'a BTreeMap<OptionName, Value>,
    /// The files of the user that set what `Known::read` names.
    pub files: &'a BTreeMap<OptionName, Vec<String>>,
    /// Packages of the system.
    pub installed: &'a HashSet<PackageAttr>,
    /// Names of the packages of the selected user of Home Manager.
    pub installed_home: &'a [String],
    /// What the generated file holds.
    pub saved: &'a ManagedState,
    /// What it will hold with the staged changes.
    pub plan: &'a ManagedState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowKind {
    Option,
    Package,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowState {
    /// Nothing to do.
    Fits,
    /// Fits because of a change that is not saved yet.
    Staged,
    Set,
    /// The user keeps the present value.
    Kept,
    /// The app holds the list in a way that cannot take what the recipe adds.
    Expression,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub kind: RowKind,
    pub name: String,
    /// Empty when nothing is set or the value is not known.
    pub now: String,
    pub then: String,
    pub state: RowState,
    pub files: Vec<String>,
    /// The present value would be replaced, so the user can keep it.
    pub keepable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Conflict {
    pub option: OptionName,
    /// What both of them do. Empty when only this recipe rules it out.
    pub title: &'static str,
    /// The user turns it off in the same change.
    pub off: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub rows: Vec<Row>,
    pub conflicts: Vec<Conflict>,
    /// Why the answers would do harm.
    pub refusals: Vec<String>,
    pub bundle: Bundle,
    pub record: Record,
}

impl Outcome {
    #[must_use = "the outcome is only computed"]
    pub fn new(form: &Form<'_>, choices: &Choices, config: &Config<'_>, memory: &Memory) -> Self {
        let id = form.recipe.id.as_str();
        let old = memory.get(id);
        let mut then = config.plan.clone();

        if let Some(old) = old {
            release(&mut then, old, memory.others(id));
        }

        let mut outcome = Self {
            conflicts: conflicts(form, choices, config),
            record: Record {
                choices: worth_keeping(form, choices),
                ticked: old.map(|old| old.ticked.clone()).unwrap_or_default(),
                ..Record::default()
            },
            ..Self::default()
        };

        for wanted in &form.settings {
            outcome.set(wanted, config, old, &mut then);
        }

        for rival in &form.rivals {
            if choices.off.contains(&rival.known.option) {
                let wanted = Wanted {
                    known: rival.known.clone(),
                    input: "false".to_owned(),
                    mode: InputMode::Typed,
                };

                outcome.set(&wanted, config, old, &mut then);
            }
        }

        for package in &form.packages {
            outcome.add(package, config, old, &mut then);
        }

        outcome.refusals = form
            .refusals
            .iter()
            .filter(|refusal| {
                !refusal
                    .unless
                    .iter()
                    .any(|known| has_value(known, config, &then))
            })
            .map(|refusal| refusal.text.to_owned())
            .collect();

        outcome.bundle = Bundle::between(config.plan, &then);
        outcome
    }

    /// Takes out what the recipe set, as far as nobody changed it since and no other recipe uses it.
    #[must_use = "the bundle is only computed"]
    pub fn removal(recipe: &str, plan: &ManagedState, memory: &Memory) -> Bundle {
        let mut then = plan.clone();

        if let Some(record) = memory.get(recipe) {
            release(&mut then, record, memory.others(recipe));
        }

        Bundle::between(plan, &then)
    }

    fn set(
        &mut self,
        wanted: &Wanted,
        config: &Config<'_>,
        old: Option<&Record>,
        then: &mut ManagedState,
    ) {
        let name = &wanted.known.option;
        let planned = config.plan.options.get(name);
        let Now {
            text,
            result,
            fits,
            adds,
            replaces,
        } = now(wanted, config);

        let kept = replaces && self.record.choices.kept.contains(name);

        // What the recipe itself put there is already out.
        let in_expression = is_list(wanted)
            && then.options.get(name).is_some_and(|other| {
                let is_same = other.mode == wanted.mode && other.input == wanted.input;
                let takes_items = other.mode == InputMode::Typed
                    && wanted.mode == InputMode::Typed
                    && separator(&wanted.known.type_name).is_some();

                !is_same && !takes_items
            });

        let state = match (fits, kept, in_expression) {
            (true, _, _) if planned != config.saved.options.get(name) => RowState::Staged,
            (true, _, _) => RowState::Fits,
            (false, true, _) => RowState::Kept,
            (false, false, true) => RowState::Expression,
            (false, false, false) => RowState::Set,
        };

        self.rows.push(Row {
            kind: RowKind::Option,
            name: name.to_string(),
            now: text,
            then: result,
            state,
            files: config
                .files
                .get(&wanted.known.read)
                .cloned()
                .unwrap_or_default(),
            keepable: replaces,
        });

        if kept {
            return;
        }

        let own = planned.is_some()
            && old
                .and_then(|old| old.settings.get(name))
                .is_some_and(|used| used.staged);

        let staged = own || state == RowState::Set;

        if staged {
            put(then, wanted, planned, &adds);
        }

        self.record.settings.insert(
            name.clone(),
            Used {
                input: if staged { adds } else { wanted.input.clone() },
                mode: wanted.mode,
                staged,
            },
        );
    }

    fn add(
        &mut self,
        wanted: &WantedPackage,
        config: &Config<'_>,
        old: Option<&Record>,
        then: &mut ManagedState,
    ) {
        let WantedPackage { attr, home } = wanted;
        let is_in = |state| packages(state).contains(&(home.as_ref(), attr));
        let planned = is_in(config.plan);

        let installed = match home {
            Some(_) => {
                let name = attr.as_str().rsplit('.').next().unwrap_or_default();
                config
                    .installed_home
                    .iter()
                    .any(|installed| installed == name)
            }
            None => config.installed.contains(attr),
        };

        // A saved package that is not planned anymore is still installed, but not for long.
        let fits = planned || (installed && !is_in(config.saved));

        self.rows.push(Row {
            kind: RowKind::Package,
            name: attr.to_string(),
            now: String::new(),
            then: String::new(),
            state: match (fits, planned && !is_in(config.saved)) {
                (true, true) => RowState::Staged,
                (true, false) => RowState::Fits,
                (false, _) => RowState::Set,
            },
            files: Vec::new(),
            keepable: false,
        });

        let own = planned
            && old.is_some_and(|old| {
                old.packages
                    .iter()
                    .any(|used| used.staged && used.is(attr, home.as_ref()))
            });

        let staged = own || !fits;

        if staged {
            packages_of(then, home.as_ref()).insert(attr.clone());
        }

        self.record.packages.push(UsedPackage {
            attr: attr.clone(),
            home: home.clone(),
            staged,
        });
    }
}

/// A typed answer that is wrong stays out of the file, since it can be a private key.
fn worth_keeping(form: &Form<'_>, choices: &Choices) -> Choices {
    let mut kept = choices.clone();

    let typed = form
        .recipe
        .questions
        .iter()
        .filter(|question| question.kind.is_typed());

    for question in typed {
        let is_right = form
            .questions
            .iter()
            .any(|asked| asked.question == question && asked.problem.is_none());

        if !is_right {
            kept.answers.remove(&question.id);
        }
    }

    kept
}

/// Keeps the priority and the host that the user gave the option.
fn put(then: &mut ManagedState, wanted: &Wanted, planned: Option<&ManagedOption>, adds: &str) {
    let type_name = &wanted.known.type_name;
    let released = then.options.get(&wanted.known.option);

    let input = match (wanted.mode, separator(type_name), released) {
        (InputMode::Typed, Some(separator), Some(released)) => {
            join(&released.input, adds, separator)
        }
        (InputMode::Expression, _, _) | (_, None, _) | (_, _, None) => adds.to_owned(),
    };

    let option = match planned {
        Some(planned) if planned.mode == wanted.mode => ManagedOption {
            input,
            ..planned.clone()
        },
        Some(_) | None => ManagedOption {
            mode: wanted.mode,
            ..ManagedOption::typed(type_name, input)
        },
    };

    then.options.insert(wanted.known.option.clone(), option);
}

fn conflicts(form: &Form<'_>, choices: &Choices, config: &Config<'_>) -> Vec<Conflict> {
    form.rivals
        .iter()
        .filter(|rival| {
            let on = Wanted {
                known: rival.known.clone(),
                input: "true".to_owned(),
                mode: InputMode::Typed,
            };

            now(&on, config).fits
        })
        .map(|rival| Conflict {
            option: rival.known.option.clone(),
            title: rival.title,
            off: choices.off.contains(&rival.known.option),
        })
        .collect()
}

fn is_expression(option: &ManagedOption) -> bool {
    option.mode == InputMode::Expression
}

fn is_list(wanted: &Wanted) -> bool {
    value_shape(&wanted.known.type_name) == ValueShape::List
}
