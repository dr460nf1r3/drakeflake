use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;
use serde::Deserialize;

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::MODULE_ARGS;
use crate::flake_target::{Target, store_relative};
use crate::nix::Nix;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ModuleArgs {
    /// The files of its modules, see [`lists_file`].
    pub files: Vec<String>,
    /// `imports` can only use what `specialArgs` holds. `_module.args` would recurse without end.
    pub takes_inputs: bool,
    pub has_home_manager: bool,
}

pub fn module_arg_files(nix: &Nix, target: &Target) -> Result<Vec<String>, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("module file list", LONG_TIMEOUT).attr(".options._module.args.files"),
    )
}

pub fn module_args(nix: &Nix, target: &Target) -> Result<ModuleArgs, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("module arguments", LONG_TIMEOUT).apply(MODULE_ARGS),
    )
}

#[must_use = "only checks the list"]
pub fn lists_file(files: &[String], relative: &Path) -> bool {
    // An imported folder is recorded as the folder, not its `default.nix`.
    let folder = relative
        .file_name()
        .is_some_and(|name| name == "default.nix")
        .then(|| relative.parent())
        .flatten();

    files.iter().any(|file| {
        store_relative(file).is_some_and(|inside| {
            let inside = Path::new(inside);
            inside == relative || folder == Some(inside)
        })
    })
}

#[cfg(test)]
mod tests;
