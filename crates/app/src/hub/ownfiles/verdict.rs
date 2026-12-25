use drakeflake_flake::{Nix, Target};
use drakeflake_render::{NixValue, OptionName};
use drakeflake_validate::display_value;
use serde_json::Value;

use super::super::values::evaluate_values;
use super::place::json;

const STORE: &str = "/nix/store/";
const STORE_HASH: usize = 32;
/// The name of every flake in the store.
const SOURCE: &str = "-source";

/// What an option has to be after the files are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub option: OptionName,
    pub expected: Expected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    Value(Value),
    /// Other files can add to it.
    Holds(Value),
    /// Something Nix computes, so only whether it can.
    AnyValue,
    /// It had no value before either.
    WasBroken,
}

impl Expected {
    pub fn written(value: &NixValue, merges: bool) -> Self {
        match json(value) {
            Some(value) if merges => Self::Holds(value),
            Some(value) => Self::Value(value),
            None => Self::AnyValue,
        }
    }

    fn is_met(&self, value: &Value) -> bool {
        match self {
            Self::Value(wanted) => same(&without_source(wanted), &without_source(value)),
            Self::Holds(wanted) => holds(wanted, value),
            Self::AnyValue | Self::WasBroken => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    AsWanted,
    Different {
        option: OptionName,
        value: String,
    },
    Broken {
        option: OptionName,
        error: String,
    },
    /// Cancelled, or without a value before the change too.
    Unknown(String),
}

/// The values that `options` have now, to be the same afterwards.
pub fn unchanged(nix: &Nix, target: &Target, options: Vec<OptionName>) -> Vec<Check> {
    let values = evaluate_values(nix, target, &options);

    options
        .into_iter()
        .zip(values)
        .map(|(option, value)| Check {
            option,
            expected: value
                .ok()
                .filter(|value| !is_error(value))
                .map_or(Expected::WasBroken, Expected::Value),
        })
        .collect()
}

pub fn verify(nix: &Nix, target: &Target, checks: &[Check]) -> Verdict {
    let options: Vec<OptionName> = checks.iter().map(|check| check.option.clone()).collect();
    let values = evaluate_values(nix, target, &options);
    let mut unknown = None;

    for (check, value) in checks.iter().zip(values) {
        let option = check.option.clone();

        match value {
            Ok(value) if is_error(&value) && check.expected == Expected::WasBroken => {
                unknown = Some("Its value could not be evaluated before either.".to_owned());
            }
            Ok(value) if is_error(&value) => {
                return Verdict::Broken {
                    option,
                    error: "Its value cannot be evaluated.".to_owned(),
                };
            }
            Ok(value) if check.expected.is_met(&value) => {}
            Ok(value) => {
                return Verdict::Different {
                    option,
                    value: display_value(&value),
                };
            }
            Err(error) if error.is_cancelled() || check.expected == Expected::WasBroken => {
                unknown = Some(error.to_string());
            }
            Err(error) => {
                return Verdict::Broken {
                    option,
                    error: error.to_string(),
                };
            }
        }
    }

    unknown.map_or(Verdict::AsWanted, Verdict::Unknown)
}

fn is_error(value: &Value) -> bool {
    value.get(drakeflake_validate::ERROR_KEY).is_some()
}

/// The write itself moves the flake in the store, and with it every file that a value names.
fn without_source(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(without_source_hash(text)),
        Value::Array(items) => items.iter().map(without_source).collect(),
        Value::Object(entries) => entries
            .iter()
            .map(|(name, entry)| (name.clone(), without_source(entry)))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
    }
}

fn without_source_hash(text: &str) -> String {
    let mut parts = text.split(STORE);
    let mut plain = parts.next().unwrap_or_default().to_owned();

    for part in parts {
        let rest = part.get(STORE_HASH..).filter(|rest| {
            rest.strip_prefix(SOURCE).is_some_and(|after| {
                !after.starts_with(|next: char| {
                    next.is_ascii_alphanumeric() || "+-._?=".contains(next)
                })
            })
        });

        plain.push_str(STORE);
        plain.push_str(rest.unwrap_or(part));
    }

    plain
}

/// A definition that moved to another file changes the order of merged values.
fn same(wanted: &Value, value: &Value) -> bool {
    match (wanted, value) {
        (Value::Array(wanted), Value::Array(value)) => sorted(wanted) == sorted(value),
        (Value::String(wanted), Value::String(value)) => {
            let lines = |text: &str| {
                let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
                lines.sort_unstable();
                lines
            };

            lines(wanted) == lines(value)
        }
        (Value::Number(wanted), Value::Number(value)) => wanted.as_f64() == value.as_f64(),
        _ => wanted == value,
    }
}

fn sorted(items: &[Value]) -> Vec<String> {
    let mut texts: Vec<String> = items.iter().map(Value::to_string).collect();
    texts.sort_unstable();
    texts
}

fn holds(wanted: &Value, value: &Value) -> bool {
    match (wanted, value) {
        (Value::Array(wanted), Value::Array(items)) => wanted
            .iter()
            .all(|wanted| items.iter().any(|item| same(wanted, item)) || is_cut(items)),
        (Value::String(wanted), Value::String(value)) => value.contains(wanted.trim_end()),
        _ => same(wanted, value),
    }
}

/// Long lists are cut and end in a marker.
fn is_cut(items: &[Value]) -> bool {
    items.last().is_some_and(Value::is_object)
}

#[cfg(test)]
mod tests;
