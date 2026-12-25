//! The flake as it was at a commit.

use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_flake::folder_ref;
use drakeflake_git::Repository;

/// Nix needs the whole hash.
pub(super) fn flake_at(context: &Context, dir: &Path, commit: &str) -> Option<String> {
    let whole = Repository::at(context, dir).commit(commit)?;
    let folder = folder_ref(dir);
    let joint = if folder.contains('?') { '&' } else { '?' };
    Some(format!("{folder}{joint}rev={whole}"))
}

#[cfg(test)]
mod tests;
