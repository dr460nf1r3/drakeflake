use drakeflake_state::{Argument, ArgumentName, Customisation, Extra, Patch, PatchName};
use drakeflake_validate::{parse_expression, parse_package};
use serde_json::{Value, json};

use super::{CustomiseModel, Job};
use crate::hub::CustomiseNumber;
use crate::hub::customise::{Answer, CustomiseMsg};

impl CustomiseModel {
    pub(super) fn handle(&mut self, message: CustomiseMsg) {
        match message {
            CustomiseMsg::Reset => {
                self.close();
                self.vanished.clear();
            }
            CustomiseMsg::Done(number, answer) => self.done(number, answer),
            CustomiseMsg::Vanished(vanished) => self.vanished = vanished,
        }
    }

    fn done(&mut self, number: CustomiseNumber, answer: Answer) {
        if self.job == Job::None || number != self.number {
            return;
        }

        let job = self.end();

        match answer {
            Answer::Loaded(Ok(Some(loaded))) => self.loaded = Some(loaded),
            Answer::Loaded(Ok(None)) => {
                self.error = format!("{} is not a package of this nixpkgs.", self.attr);
            }
            Answer::Loaded(Err(error)) => self.error = error.to_string(),
            Answer::Patch(Ok(patch)) => self.patch = Some(patch),
            Answer::Patch(Err(error)) => self.error = error.to_string(),
            Answer::Verified(Ok(rebuilds)) => {
                self.checked = true;
                self.rebuilds = rebuilds;

                if job == Job::Stage {
                    self.stage_draft();
                }
            }
            Answer::Verified(Err(error)) => {
                self.culprit = error.argument().cloned();
                self.error = error.to_string();
            }
        }
    }

    pub(super) fn unstaged_text(&self) -> String {
        if self.draft == self.staged {
            String::new()
        } else {
            json!(self.draft).to_string()
        }
    }

    pub(super) fn edit(&mut self, change: impl FnOnce(&mut Customisation)) {
        if matches!(self.job, Job::Check | Job::Stage) {
            self.stop();
        }

        self.clear_error();
        self.checked = false;
        self.rebuilds = None;
        change(&mut self.draft);
        self.refresh();
    }

    pub(super) fn change_argument(&mut self, name: &str, kind: &str, value: Value) -> String {
        let name = match name.parse::<ArgumentName>() {
            Ok(name) => name,
            Err(error) => return error.to_string(),
        };

        match argument(kind, value) {
            Ok(argument) => {
                self.edit(|draft| {
                    draft.arguments.insert(name, argument);
                });
                String::new()
            }
            Err(error) => error,
        }
    }

    pub(super) fn change_extra(&mut self, name: &str, lines: &str) -> String {
        let extra = match name.parse::<Extra>() {
            Ok(extra) => extra,
            Err(error) => return error.to_string(),
        };

        let entries: Vec<String> = lines
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();

        if extra.holds_packages()
            && let Some(error) = entries.iter().find_map(|attr| parse_package(attr).err())
        {
            return error.to_string();
        }

        self.edit(|draft| {
            if entries.is_empty() {
                draft.extras.remove(&extra);
            } else {
                draft.extras.insert(extra, entries);
            }
        });
        String::new()
    }
}

/// The value of an argument as its dialog sends it.
fn argument(kind: &str, value: Value) -> Result<Argument, String> {
    let argument = if kind == "nothing" {
        Argument::Nothing
    } else {
        let value = if kind == "number" {
            Value::from(whole_number(&value)?)
        } else {
            value
        };

        serde_json::from_value(Value::Object(
            core::iter::once((kind.to_owned(), value)).collect(),
        ))
        .map_err(|error| error.to_string())?
    };

    match &argument {
        Argument::Package(attr) => parse_package(attr.as_str())
            .map(drop)
            .map_err(|error| error.to_string())?,
        Argument::Packages(attrs) => {
            for attr in attrs {
                parse_package(attr.as_str()).map_err(|error| error.to_string())?;
            }
        }
        Argument::Expression(text) => parse_expression(text)
            .map(drop)
            .map_err(|error| error.to_string())?,
        Argument::Switch(_)
        | Argument::Number(_)
        | Argument::Text(_)
        | Argument::Texts(_)
        | Argument::Nothing => {}
    }

    Ok(argument)
}

/// JavaScript only knows floating point numbers, and sends `null` for text that is none.
fn whole_number(value: &Value) -> Result<i64, String> {
    value
        .as_f64()
        .filter(|number| number.fract() == 0.0_f64)
        .and_then(|number| format!("{number:.0}").parse().ok())
        .ok_or_else(|| "The value must be a whole number.".to_owned())
}

/// Two patches of one package need two files.
pub fn add_patch(draft: &mut Customisation, mut patch: Patch) {
    let taken = |name: &PatchName| draft.patches.iter().any(|known| known.name == *name);
    let stem = patch.name.as_str().trim_end_matches(".patch").to_owned();

    let free = (2_u32..)
        .map_while(|number| format!("{stem}-{number}.patch").parse().ok())
        .find(|name| !taken(name));

    if taken(&patch.name)
        && let Some(name) = free
    {
        patch.name = name;
    }

    draft.patches.push(patch);
}
