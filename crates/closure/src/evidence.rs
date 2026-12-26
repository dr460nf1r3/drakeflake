//! Which file inside of a package holds the reference to another one.

use core::time::Duration;
use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use drakeflake_explain::clean_line;
use drakeflake_flake::NIX_FEATURES;

use crate::error::ClosureError;
use crate::read::checked;

/// Nix reads the whole package, which can hold several GiB.
const TIMEOUT: Duration = Duration::from_mins(5);
const LINES: usize = 20;
const LINE_CHARS: usize = 300;

/// The answer of Nix as text for people. Nothing else is read from it.
pub fn evidence(
    exec: &Context,
    dir: Option<&Path>,
    from: &str,
    to: &str,
) -> Result<String, ClosureError> {
    let args = NIX_FEATURES
        .iter()
        .copied()
        .chain(["why-depends", "--precise", "--", from, to])
        .map(OsStr::new);

    let answer = checked(exec.run(Invocation::new("nix", args, TIMEOUT).cwd(dir))?)?;

    // The first line only repeats `from`.
    let lines: Vec<String> = answer
        .stdout()
        .lines()
        .skip(1)
        .take(LINES)
        .map(|line| clean_line(line).chars().take(LINE_CHARS).collect())
        .collect();

    if lines.is_empty() {
        return Err(ClosureError::NoEvidence);
    }

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests;
