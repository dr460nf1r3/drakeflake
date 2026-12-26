#[cfg(test)]
mod tests;

use drakeflake_render::{NixValue, render_value};
use drakeflake_state::{InputMode, ManagedOption, ManagedState};
use drakeflake_validate::{OptionType, json_to_nix, parse_input};
use serde_json::Value;

use super::{Config, is_expression, is_list};
use crate::form::Wanted;
use crate::items::{items, separator};
use crate::world::Known;

/// The key under which an evaluated package has its name and version.
const PACKAGE: &str = "_drakeflakeDrv";

/// How an option is now, next to what a recipe wants from it.
pub struct Now {
    pub text: String,
    /// The value after staging.
    pub result: String,
    pub fits: bool,
    /// What has to be typed. For a list only what is missing from the other files.
    pub adds: String,
    /// Another value would be gone.
    pub replaces: bool,
}

pub fn now(wanted: &Wanted, config: &Config<'_>) -> Now {
    let name = &wanted.known.option;
    let planned = config.plan.options.get(name);

    // With a staged change of the same option, the evaluated value is the one from before it.
    let outdated = config.saved.options.get(name) != planned;
    let evaluated = wanted.known.value(config.values).filter(|_| !outdated);

    separator(&wanted.known.type_name)
        .filter(|_| wanted.mode == InputMode::Typed)
        .map_or_else(
            || single(wanted, planned, evaluated),
            |separator| list(wanted, planned, evaluated, separator),
        )
}

/// Whether an option holds something once `then` is applied.
pub fn has_value(known: &Known, config: &Config<'_>, then: &ManagedState) -> bool {
    if let Some(option) = then.options.get(&known.option) {
        return is_expression(option) || !matches!(option.input.trim(), "" | "null" | "false");
    }

    // The evaluated value has what the generated file adds, and that goes away.
    let gone = config.saved.options.get(&known.option);

    let separator = separator(&known.type_name);

    let is_gone = |item: &Value| {
        gone.is_some_and(|option| {
            separator.map_or_else(
                || {
                    json_to_nix(item)
                        .is_some_and(|value| option.input.contains(&render_value(&value)))
                },
                |separator| {
                    as_typed(item)
                        .is_some_and(|item| items(&option.input, separator).contains(&&*item))
                },
            )
        })
    };

    match known.value(config.values) {
        None | Some(Value::Null | Value::Bool(false)) => false,
        Some(Value::Array(all)) => all.iter().any(|item| !is_gone(item)),
        Some(Value::String(text)) => gone.is_none() && !text.is_empty(),
        Some(Value::Object(keys)) => gone.is_none() && !keys.is_empty(),
        Some(Value::Bool(true) | Value::Number(_)) => gone.is_none(),
    }
}

fn single(wanted: &Wanted, planned: Option<&ManagedOption>, evaluated: Option<&Value>) -> Now {
    let ty = OptionType::from(wanted.known.type_name.as_str());

    let nix = |input: &str, mode| match (mode, parse_input(&ty, input)) {
        (InputMode::Typed, Ok(NixValue::Raw(expression))) => expression,
        (InputMode::Typed, Ok(value)) => render_value(&value),
        (InputMode::Typed, Err(_)) | (InputMode::Expression, _) => input.to_owned(),
    };

    let result = nix(&wanted.input, wanted.mode);
    let text = planned.map_or_else(
        || {
            evaluated
                .and_then(json_to_nix)
                .map(|value| render_value(&value))
                .unwrap_or_default()
        },
        |option| nix(&option.input, option.mode),
    );

    let fits = text == result || evaluated.is_some_and(|value| holds(value, &result));

    Now {
        fits,
        replaces: !fits && !text.is_empty() && !is_list(wanted),
        adds: wanted.input.clone(),
        text,
        result,
    }
}

fn list(
    wanted: &Wanted,
    planned: Option<&ManagedOption>,
    evaluated: Option<&Value>,
    separator: char,
) -> Now {
    let goal = items(&wanted.input, separator);
    let is_default =
        evaluated.is_some_and(|value| is_default(wanted.known.default.as_ref(), value));

    let planned: Vec<&str> = planned
        .filter(|option| !is_expression(option))
        .map(|option| items(&option.input, separator))
        .unwrap_or_default();

    let evaluated: Vec<String> = evaluated
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(as_typed)
        .collect();

    let is_evaluated = |item: &str| {
        evaluated
            .iter()
            .any(|found| found == item || (separator == ' ' && is_package(found, item)))
    };

    let missing: Vec<&str> = goal
        .iter()
        .copied()
        .filter(|item| !planned.contains(item) && !is_evaluated(item))
        .collect();

    // Any value replaces the default as a whole.
    let resets = is_default && !missing.is_empty();

    // What the generated file adds is evaluated too, but goes away with it.
    let adds: Vec<&str> = goal
        .iter()
        .copied()
        .filter(|item| resets || planned.contains(item) || !is_evaluated(item))
        .collect();

    let current: Vec<&str> = if evaluated.is_empty() {
        planned
    } else {
        evaluated.iter().map(String::as_str).collect()
    };

    Now {
        text: current.join(", "),
        result: if resets {
            goal.join(", ")
        } else {
            [current, missing.clone()].concat().join(", ")
        },
        fits: missing.is_empty(),
        adds: adds.join(&separator.to_string()),
        replaces: false,
    }
}

fn is_default(default: Option<&String>, evaluated: &Value) -> bool {
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");

    default
        .zip(json_to_nix(evaluated))
        .is_some_and(|(default, value)| words(default) == words(&render_value(&value)))
}

/// Whether every item of a written list is in the evaluated one.
fn holds(evaluated: &Value, list: &str) -> bool {
    let wanted: Vec<String> = evaluated
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(json_to_nix)
        .map(|item| render_value(&item))
        .filter(|item| list.contains(item))
        .collect();

    !wanted.is_empty() && list == format!("[ {} ]", wanted.join(" "))
}

/// An evaluated item of a list as the user would type it.
fn as_typed(item: &Value) -> Option<String> {
    match item {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(item.to_string()),
        Value::Object(_) => Some(item.get(PACKAGE)?.as_str()?.to_owned()),
        Value::Null | Value::Array(_) => None,
    }
}

/// `found` is a name with a version, such as `proton-ge-bin-GE-Proton9-1`.
fn is_package(found: &str, attr: &str) -> bool {
    let name = attr.rsplit('.').next().unwrap_or(attr);

    found
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}
