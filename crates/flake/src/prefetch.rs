//! Sources that Nix downloads and hashes itself.

use std::path::{Path, PathBuf};

use drakeflake_exec::LONG_TIMEOUT;
use serde::Deserialize;

use crate::command::parse_json;
use crate::error::FlakeError;
use crate::flake_target::Target;
use crate::nix::Nix;

/// An archive that Nix unpacked into the store.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prefetched {
    pub hash: String,
    pub store_path: PathBuf,
    pub locked: PrefetchedLock,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrefetchedLock {
    pub last_modified: i64,
}

/// The hash is the one that `fetchTarball` and `fetchFromGitHub` check.
pub fn prefetch(nix: &Nix, target: &Target, url: &str) -> Result<Prefetched, FlakeError> {
    let args = ["flake", "prefetch", "--json", "--", url];
    let answer = target.run_nix(nix, args, LONG_TIMEOUT)?;
    parse_json(&answer, "source")
}

/// The bytes a path of the store takes. `nix path-info --size` prints them behind the path.
#[must_use = "only reads the size"]
pub fn store_size(nix: &Nix, target: &Target, path: &Path) -> Option<u64> {
    let args = ["path-info", "--size", "--", path.to_str()?];
    let answer = target.run_nix(nix, args, LONG_TIMEOUT).ok()?;
    answer.split_whitespace().last()?.parse().ok()
}
