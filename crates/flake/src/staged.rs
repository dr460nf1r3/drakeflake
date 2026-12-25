//! The system of a flake with other settings than the ones in its files, built from a file of its own.

use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{OptionName, render_string, split_option_name};
use serde_json::{Map, Value};

use crate::command::{failure, json_arg, parse_json, run_nix, run_nix_raw};
use crate::error::FlakeError;
use crate::expr::{STAGED, VALUES, fill, resolve};
use crate::flake_target::{Target, flake_ref, validate_flake, validate_host};
use crate::nix::Nix;
use crate::options::WantedOption;
use crate::pool::with_eval_slot;

const SYSTEM: &str = "config.system.build.toplevel";

/// Where the system to look at is written down.
#[derive(Debug, Clone, Copy)]
pub enum SystemSource<'a> {
    Flake(&'a Target),
    /// A file with the text of [`staged_system`]. `dir` is the flake folder.
    File {
        file: &'a Path,
        dir: &'a Path,
    },
}

impl SystemSource<'_> {
    /// The derivation of the system, so that later steps need no evaluation.
    pub fn derivation(self, nix: &Nix) -> Result<String, FlakeError> {
        let found = with_eval_slot(nix, || match self {
            Self::Flake(target) => {
                let system = target.installable(&format!(".{SYSTEM}"))?;
                target.run_nix(nix, ["path-info", "--derivation", &system], LONG_TIMEOUT)
            }
            Self::File { file, dir } => {
                let file = file.to_string_lossy();
                let args = ["path-info", "--derivation", "--file", &file, SYSTEM];
                run_nix(nix, Some(dir), args, LONG_TIMEOUT)
            }
        })??;

        Ok(found.trim().to_owned())
    }

    /// As [`crate::eval_values`]. One value that fails uncatchably fails them all.
    pub fn values(
        self,
        nix: &Nix,
        options: &[OptionName],
    ) -> Result<Map<String, Value>, FlakeError> {
        match self {
            Self::Flake(target) => crate::values::eval_values(nix, target, options),
            Self::File { file, dir } => {
                let wanted: Vec<WantedOption> = options
                    .iter()
                    .map(|name| WantedOption::new(name.as_str(), split_option_name(name.as_str())))
                    .collect();

                let apply = format!("({}) {}", resolve(VALUES)?, json_arg(&wanted)?);
                let file = file.to_string_lossy();
                let args = ["eval", "--json", "--file", &file, "--apply", &apply];
                parse_json(&run_nix(nix, Some(dir), args, LONG_TIMEOUT)?, "values")
            }
        }
    }
}

/// The system of `target` with `settings` in place of the modules `replaced`, relative to the flake folder.
pub fn staged_system(
    target: &Target,
    settings: &Path,
    replaced: &[&Path],
) -> Result<String, FlakeError> {
    validate_flake(&target.flake)?;
    validate_host(target.host.as_str())?;

    let quoted: Vec<String> = replaced
        .iter()
        .map(|path| render_string(&path.to_string_lossy()))
        .collect();

    fill(
        STAGED,
        &[
            ("__FLAKE__", &render_string(&flake_ref(&target.flake))),
            ("__KIND__", target.kind.attr()),
            ("__HOST__", &render_string(target.host.as_str())),
            ("__REPLACED__", &format!("[ {} ]", quoted.join(" "))),
            ("__SETTINGS__", &render_string(&settings.to_string_lossy())),
        ],
    )
}

/// What building `derivation` would do, in the words of Nix.
pub fn dry_build(nix: &Nix, derivation: &str) -> Result<String, FlakeError> {
    let output = format!("{derivation}^out");
    let args = ["build", "--dry-run", "--no-link", &output];
    let answer = run_nix_raw(nix, None, args, LONG_TIMEOUT, log::Level::Warn)?;

    if answer.success() {
        Ok(answer.stderr().to_owned())
    } else {
        Err(failure(answer.stderr()))
    }
}

#[cfg(test)]
mod tests;
