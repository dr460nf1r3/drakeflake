use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{OptionName, UserName, split_option_name};
use serde::{Deserialize, Serialize};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::ENTRIES;
use crate::flake_target::{SystemKind, Target};
use crate::nix::Nix;
use crate::tree::OptionSource;

/// The named entries of one option, such as the users of `users.users`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Entries {
    pub names: Vec<String>,
    /// Only those of files that are not part of nixpkgs or Home Manager.
    pub definitions: Vec<EntryDefinition>,
    /// The options below an entry that have no value unless someone sets them.
    pub required: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct EntryDefinition {
    pub name: String,
    pub file: String,
    /// What the file sets, below the entry.
    pub paths: Vec<Vec<String>>,
}

pub fn entries(nix: &Nix, target: &Target, parent: &OptionName) -> Result<Entries, FlakeError> {
    let (tree, loc) = place(target.kind, split_option_name(parent.as_str()));
    let evaluate = |required: &str| {
        let template = tree.specialise(ENTRIES, &[("__REQUIRED__", required)])?;
        let apply = format!("({template}) {}", json_arg(&loc)?);

        target.eval_json(nix, &Query::new("entries", LONG_TIMEOUT).apply(&apply))
    };

    // A type without a real entry can fail in a way that Nix cannot catch.
    evaluate("true").or_else(|error| {
        if error.is_cancelled() || error.is_timeout() {
            return Err(error);
        }

        log::debug!("entries of {parent} without the needed options: {error}");
        evaluate("false")
    })
}

pub fn place(kind: SystemKind, mut loc: Vec<String>) -> (OptionSource, Vec<String>) {
    match loc.as_slice() {
        [home, users, user, _, ..] if home == "home-manager" && users == "users" => {
            let user = UserName::from(user);
            (OptionSource::HomeManager(user), loc.split_off(3))
        }
        _ => (kind.into(), loc),
    }
}

#[cfg(test)]
mod tests;
