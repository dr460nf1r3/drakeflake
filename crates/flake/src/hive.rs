use std::path::{Path, PathBuf};

use drakeflake_exec::{LONG_TIMEOUT, SHORT_TIMEOUT};
use drakeflake_render::render_string;

use crate::command::{failure, parse_json, run_nix_raw};
use crate::error::FlakeError;
use crate::flake_target::{folder_ref, local_flake_dir, validate_flake};
use crate::hosts::is_missing_output;
use crate::nix::Nix;

pub const HIVE_OUTPUT: &str = "colmenaHive";
const COLMENA_INPUT: &str = "colmena";
const NIXOS_ANYWHERE_INPUT: &str = "nixos-anywhere";

/// A `colmenaHive` output, as colmena's `makeHive` builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hive {
    /// `__schema`, for example `v0.5`. `None` for an output that lacks it.
    pub schema: Option<String>,
}

/// `None` for a flake without a `colmenaHive` output. Reads only the schema, never a node.
pub fn find_hive(nix: &Nix, flake: &str) -> Result<Option<Hive>, FlakeError> {
    validate_flake(flake)?;

    let installable = format!("{}#{HIVE_OUTPUT}", flake.trim());
    let cwd = local_flake_dir(flake);

    let captured = run_nix_raw(
        nix,
        cwd.as_deref(),
        [
            "eval",
            "--json",
            &installable,
            "--apply",
            "hive: hive.__schema or null",
        ],
        SHORT_TIMEOUT,
        log::Level::Debug,
    )?;

    if captured.success() {
        let schema: Option<String> = parse_json(captured.stdout(), "hive schema")?;
        log::debug!("{} is a hive (schema {schema:?})", flake.trim());
        return Ok(Some(Hive { schema }));
    }

    if is_missing_output(captured.stderr(), HIVE_OUTPUT) {
        log::debug!("{} has no {HIVE_OUTPUT}", flake.trim());
        return Ok(None);
    }

    Err(failure(captured.stderr()))
}

/// Builds the flake's own `colmena` input, applying its `follows` as the flake's devshell does.
/// `None` when the flake has no such input. This can be a local cargo build that takes minutes.
pub fn colmena_from_input(nix: &Nix, flake_dir: &Path) -> Result<Option<PathBuf>, FlakeError> {
    program_from_input(nix, flake_dir, COLMENA_INPUT)
}

/// As [`colmena_from_input`], for the flake's own `nixos-anywhere` input.
pub fn nixos_anywhere_from_input(
    nix: &Nix,
    flake_dir: &Path,
) -> Result<Option<PathBuf>, FlakeError> {
    program_from_input(nix, flake_dir, NIXOS_ANYWHERE_INPUT)
}

/// The input, its package and its program share one name for both tools.
fn program_from_input(
    nix: &Nix,
    flake_dir: &Path,
    input: &str,
) -> Result<Option<PathBuf>, FlakeError> {
    let expression = format!(
        "(builtins.getFlake {}).inputs.{input}.packages.${{builtins.currentSystem}}.{input}",
        render_string(&folder_ref(flake_dir))
    );

    let captured = run_nix_raw(
        nix,
        Some(flake_dir),
        [
            "build",
            "--no-link",
            "--print-out-paths",
            "--impure",
            "--expr",
            &expression,
        ],
        LONG_TIMEOUT,
        log::Level::Warn,
    )?;

    if is_missing_output(captured.stderr(), input) {
        log::info!("{} has no {input} input", flake_dir.display());
        return Ok(None);
    }

    if !captured.success() {
        return Err(failure(captured.stderr()));
    }

    let out = captured
        .stdout()
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .ok_or(FlakeError::NoOutputPath)?;

    Ok(Some(Path::new(out).join("bin").join(input)))
}

#[cfg(test)]
mod tests;
