//! What each file sets an option to, and what the option would be without it.

use std::collections::BTreeMap;

use drakeflake_render::UserName;
use serde::Deserialize;
use serde_json::Value;

use crate::command::{json_arg, parse_json};
use crate::error::FlakeError;
use crate::expr::SET_OPTIONS;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::shard::{Broken, EvalJob, Output, Shard, eval_with_retries};
use crate::tree::OptionSource;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SetOption {
    /// `None` for an option of the system.
    pub user: Option<UserName>,
    /// Without the prefix of the user.
    pub loc: Vec<String>,
    pub value: Value,
    /// Only those that count. One with a lower priority than another is not among them.
    pub definitions: Vec<Definition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Definition {
    pub file: String,
    /// `None` when the option has no value without it.
    #[serde(default, deserialize_with = "present")]
    pub without: Option<Value>,
}

/// `null` is a value like any other.
fn present<'de, D>(value: D) -> Result<Option<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Value::deserialize(value).map(Some)
}

/// Those of the `wanted` names that are options of the system or of one of its Home Manager users.
pub fn set_options(
    nix: &Nix,
    target: &Target,
    wanted: &[Vec<String>],
) -> Result<Vec<SetOption>, FlakeError> {
    let template =
        OptionSource::System.specialise(SET_OPTIONS, &[("__WANTED__", &json_arg(&wanted)?)])?;

    let dir = target.local_dir();

    let job = EvalJob {
        what: "set options",
        installable: &target.config_ref()?,
        cwd: dir.as_deref(),
        template: &template,
        broken: Broken::Skip,
        output: Output::Flat,
        split: 1,
        lock: None,
    };

    let mut skip = Vec::new();
    let answer = eval_with_retries(nix, job, &Shard::single(), &mut skip, &|_| {})?;

    if !skip.is_empty() {
        log::debug!("definitions that fail to evaluate: {}", skip.join(", "));
    }

    let found: BTreeMap<String, SetOption> = parse_json(&answer, "set options")?;
    Ok(found.into_values().collect())
}

#[cfg(test)]
mod tests;
