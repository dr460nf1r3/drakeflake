use drakeflake_exec::SHORT_TIMEOUT;
use drakeflake_render::{OptionName, split_option_name};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Map, Value};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{CHECK, VALUE, VALUES, fill, resolve};
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::options::WantedOption;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeCheck {
    Valid,
    Invalid(String),
    Failed(String),
    Unknown,
}

/// Anything that does not fit, as a whole or per field, reads as unknown instead of failing the check.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Tolerant<T> {
    Valid(T),
    Invalid(IgnoredAny),
}

impl<T> Default for Tolerant<T> {
    fn default() -> Self {
        Self::Invalid(IgnoredAny)
    }
}

impl<T> Tolerant<T> {
    fn valid(self) -> Option<T> {
        match self {
            Self::Valid(value) => Some(value),
            Self::Invalid(IgnoredAny) => None,
        }
    }
}

#[derive(Debug, Deserialize)]
struct CheckOutcome {
    #[serde(rename = "type", default)]
    type_name: Tolerant<String>,
    #[serde(default)]
    result: Tolerant<CheckResult>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CheckResult {
    Ok,
    Invalid,
    Error,
    #[serde(other)]
    Unknown,
}

impl From<CheckOutcome> for TypeCheck {
    fn from(outcome: CheckOutcome) -> Self {
        let type_name = outcome
            .type_name
            .valid()
            .unwrap_or_else(|| "unspecified".to_owned());

        match outcome.result.valid() {
            Some(CheckResult::Ok) => Self::Valid,
            Some(CheckResult::Invalid) => Self::Invalid(type_name),
            Some(CheckResult::Error) => Self::Failed(format!(
                "evaluating the value failed (expected {type_name})"
            )),
            Some(CheckResult::Unknown) | None => Self::Unknown,
        }
    }
}

pub fn check_value(
    nix: &Nix,
    target: &Target,
    option_name: &OptionName,
    nix_value: &str,
) -> Result<TypeCheck, FlakeError> {
    let loc = split_option_name(option_name.as_str());
    let apply = format!(
        "({}) {}",
        fill(CHECK, &[("__VALUE__", nix_value)])?,
        json_arg(&loc)?
    );

    let outcome: Tolerant<CheckOutcome> =
        target.eval_json(nix, &Query::new("type check", SHORT_TIMEOUT).apply(&apply))?;

    let check = type_check_of(outcome);

    log::debug!("type check of {option_name}: {check:?}");
    Ok(check)
}

fn type_check_of(outcome: Tolerant<CheckOutcome>) -> TypeCheck {
    outcome.valid().map_or(TypeCheck::Unknown, TypeCheck::from)
}

pub fn eval_value(
    nix: &Nix,
    target: &Target,
    option_name: &OptionName,
) -> Result<Value, FlakeError> {
    let loc = split_option_name(option_name.as_str());
    let apply = format!("({}) {}", resolve(VALUE)?, json_arg(&loc)?);

    target.eval_json(nix, &Query::new("value", SHORT_TIMEOUT).apply(&apply))
}

/// An uncatchable failure of one value fails the whole batch.
pub fn eval_values(
    nix: &Nix,
    target: &Target,
    option_names: &[OptionName],
) -> Result<Map<String, Value>, FlakeError> {
    let wanted: Vec<WantedOption> = option_names
        .iter()
        .map(|name| WantedOption::new(name.as_str(), split_option_name(name.as_str())))
        .collect();

    let apply = format!("({}) {}", resolve(VALUES)?, json_arg(&wanted)?);

    target.eval_json(nix, &Query::new("values", SHORT_TIMEOUT).apply(&apply))
}

#[cfg(test)]
mod tests;
