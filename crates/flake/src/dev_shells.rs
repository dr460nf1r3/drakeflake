//! The development shells of a folder with a flake. They are read without building anything, and
//! every call runs in the folder, so its path never becomes part of a flake reference.

use core::fmt::Write as _;
use core::time::Duration;
use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_render::render_string;
use serde::{Deserialize, Serialize};

use crate::command::{failure, parse_json, run_nix, run_nix_raw};
use crate::error::FlakeError;
use crate::expr::DEV_SHELLS;
use crate::foreign::{READ_ONLY, platform};
use crate::hosts::is_missing_output;
use crate::nix::Nix;

const TIMEOUT: Duration = Duration::from_mins(5);
const OUTPUT: &str = "devShells";

#[derive(Debug, Default)]
pub struct DevShells {
    pub shells: Vec<DevShell>,
    /// Platforms other than this one that the flake has shells for.
    pub other_platforms: usize,
}

#[derive(Debug)]
pub struct DevShell {
    pub name: String,
    pub facts: Result<ShellFacts, FlakeError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShellFacts {
    pub packages: Vec<ShellPackage>,
    /// Commands run when the shell opens.
    pub hook: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellPackage {
    pub name: String,
    pub version: String,
}

pub fn read_shells(nix: &Nix, dir: &Path) -> Result<DevShells, FlakeError> {
    let platform = platform();

    let Some(platforms) = names(nix, dir, OUTPUT)? else {
        return Ok(DevShells::default());
    };

    let other_platforms = platforms.iter().filter(|name| **name != platform).count();

    if other_platforms == platforms.len() {
        return Ok(DevShells {
            shells: Vec::new(),
            other_platforms,
        });
    }

    let output = format!("{OUTPUT}.{platform}");

    let shells = match facts(nix, dir, &output, DEV_SHELLS) {
        Ok(found) => found
            .into_iter()
            .map(|(name, facts)| DevShell {
                name,
                facts: Ok(facts),
            })
            .collect(),
        Err(error) if error.is_cancelled() || error.is_timeout() => return Err(error),
        Err(_) => each_alone(nix, dir, &output)?,
    };

    Ok(DevShells {
        shells,
        other_platforms,
    })
}

/// Evaluates the shell as far as building it would, and builds nothing.
pub fn check_shell(nix: &Nix, dir: &Path, installable: &str) -> Result<(), FlakeError> {
    let attribute = format!("{installable}.drvPath");
    let args = ["eval", "--raw"]
        .into_iter()
        .chain(READ_ONLY)
        .chain(["--", attribute.as_str()]);

    run_nix(nix, Some(dir), args, TIMEOUT).map(drop)
}

/// The shell for `nix develop`, run in the folder of the flake. `None` for a name that Nix has no
/// way to take: quotes end an attribute, and nothing escapes them.
#[must_use = "the reference is only built"]
pub fn shell_installable(name: &str) -> Option<String> {
    if name.is_empty() || name.contains(|ch: char| ch == '"' || ch.is_control()) {
        return None;
    }

    // Nix decodes the part behind `#`, and reads `^` as the start of the outputs.
    let mut encoded = String::new();

    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            _ = write!(encoded, "%{byte:02X}");
        }
    }

    Some(format!(".#{OUTPUT}.{}.\"{encoded}\"", platform()))
}

/// One broken shell must not hide the others.
fn each_alone(nix: &Nix, dir: &Path, output: &str) -> Result<Vec<DevShell>, FlakeError> {
    let mut shells = Vec::new();

    for name in names(nix, dir, output)?.unwrap_or_default() {
        let key = render_string(&name);
        let apply = format!("all: ({DEV_SHELLS}) {{ {key} = all.{key}; }}");

        let facts = match facts(nix, dir, output, &apply) {
            Ok(mut found) => found.remove(&name).ok_or_else(|| missing(&name)),
            Err(error) if error.is_cancelled() || error.is_timeout() => return Err(error),
            Err(error) => Err(error),
        };

        shells.push(DevShell { name, facts });
    }

    Ok(shells)
}

fn missing(name: &str) -> FlakeError {
    FlakeError::MissingAttribute {
        attr: name.to_owned(),
        output: String::new(),
    }
}

fn facts(
    nix: &Nix,
    dir: &Path,
    output: &str,
    apply: &str,
) -> Result<BTreeMap<String, ShellFacts>, FlakeError> {
    parse_json(
        &run_nix(nix, Some(dir), eval(output, apply), TIMEOUT)?,
        "development shells",
    )
}

/// `None` when the flake does not have the output.
fn names(nix: &Nix, dir: &Path, output: &str) -> Result<Option<Vec<String>>, FlakeError> {
    let args = eval(output, "builtins.attrNames");
    let captured = run_nix_raw(nix, Some(dir), args, TIMEOUT, log::Level::Debug)?;

    if captured.success() {
        parse_json(captured.stdout(), "shell names").map(Some)
    } else if is_missing_output(captured.stderr(), output) {
        Ok(None)
    } else {
        Err(failure(captured.stderr()))
    }
}

fn eval(output: &str, apply: &str) -> Vec<String> {
    let installable = format!(".#{output}");

    ["eval", "--json"]
        .into_iter()
        .chain(READ_ONLY)
        .chain(["--apply", apply, "--", &installable])
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
