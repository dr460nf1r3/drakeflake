use drakeflake_render::{NixValue, render_value};
use drakeflake_state::ManagedOption;
use drakeflake_validate::{OptionType, json_to_nix, parse_input};
use serde_json::Value;

use super::{Config, is_expression, items, separator};
use crate::form::Wanted;
use crate::world::key_of;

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
    let evaluated = evaluated(wanted, config).filter(|_| !outdated);

    separator(&wanted.known.type_name).map_or_else(
        || single(wanted, planned, evaluated),
        |separator| list(wanted, planned, evaluated, separator),
    )
}

fn evaluated<'a>(wanted: &Wanted, config: &Config<'a>) -> Option<&'a Value> {
    let known = &wanted.known;
    let value = config.values.get(&known.read)?;

    if known.read == known.option {
        Some(value)
    } else {
        value.get(key_of(&known.option)?)
    }
}

fn single(wanted: &Wanted, planned: Option<&ManagedOption>, evaluated: Option<&Value>) -> Now {
    let ty = OptionType::from(wanted.known.type_name.as_str());

    let nix = |input: &str| match parse_input(&ty, input) {
        Ok(NixValue::Raw(expression)) => expression,
        Ok(value) => render_value(&value),
        Err(_) => input.to_owned(),
    };

    let result = nix(&wanted.input);
    let text = planned.map_or_else(
        || {
            evaluated
                .and_then(json_to_nix)
                .map(|value| render_value(&value))
                .unwrap_or_default()
        },
        |option| {
            if is_expression(option) {
                option.input.clone()
            } else {
                nix(&option.input)
            }
        },
    );

    let fits = text == result;

    Now {
        fits,
        replaces: !fits && !text.is_empty(),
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

    let planned: Vec<&str> = planned
        .filter(|option| !is_expression(option))
        .map(|option| items(&option.input, separator))
        .unwrap_or_default();

    let evaluated: Vec<&str> = evaluated
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().or_else(|| item.get(PACKAGE)?.as_str()))
        .collect();

    let is_evaluated = |item: &str| {
        evaluated
            .iter()
            .any(|found| *found == item || (separator == ' ' && is_package(found, item)))
    };

    // What the generated file adds is evaluated too, but goes away with it.
    let adds: Vec<&str> = goal
        .iter()
        .copied()
        .filter(|item| planned.contains(item) || !is_evaluated(item))
        .collect();

    let missing: Vec<&str> = goal
        .iter()
        .copied()
        .filter(|item| !planned.contains(item) && !is_evaluated(item))
        .collect();

    let current = if evaluated.is_empty() {
        planned
    } else {
        evaluated.clone()
    };

    Now {
        text: current.join(", "),
        result: current
            .iter()
            .chain(&missing)
            .copied()
            .collect::<Vec<_>>()
            .join(", "),
        fits: missing.is_empty(),
        adds: adds.join(&separator.to_string()),
        replaces: false,
    }
}

/// `found` is a name with a version, such as `proton-ge-bin-GE-Proton9-1`.
fn is_package(found: &str, attr: &str) -> bool {
    let name = attr.rsplit('.').next().unwrap_or(attr);

    found
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}
