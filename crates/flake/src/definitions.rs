use drakeflake_exec::SHORT_TIMEOUT;
use drakeflake_render::{OptionName, split_option_name};
use serde::Deserialize;

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{DEFINITIONS, fill};
use crate::flake_target::Target;
use crate::nix::Nix;

/// Where the value of an option comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Definitions {
    #[serde(rename = "default")]
    pub has_default: bool,
    /// Files with a lower priority than the winning one are not among them.
    pub files: Vec<String>,
}

/// `None` for an option that the configuration does not have.
pub fn definitions(
    nix: &Nix,
    target: &Target,
    option: &OptionName,
) -> Result<Option<Definitions>, FlakeError> {
    let loc = split_option_name(option.as_str());
    let apply = format!("({}) {}", fill(DEFINITIONS, &[])?, json_arg(&loc)?);

    target.eval_json(nix, &Query::new("definitions", SHORT_TIMEOUT).apply(&apply))
}

#[cfg(test)]
mod tests;
