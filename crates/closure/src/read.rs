use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, Invocation};
use drakeflake_flake::NIX_FEATURES;
use serde::Deserialize;

use crate::error::ClosureError;
use crate::graph::Closure;

const TIMEOUT: Duration = Duration::from_secs(60);
const SYSTEM: &str = "/run/current-system";
/// Below the home folder. Home Manager without NixOS installs into the first.
const PROFILES: [&str; 3] = [
    ".local/state/nix/profiles/home-manager",
    ".local/state/nix/profiles/profile",
    ".nix-profile",
];

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    pub nar_size: u64,
    pub references: Vec<String>,
}

/// The store paths of the running system and of this user's own profiles, the system first.
#[must_use = "only looks up the paths"]
pub fn roots(home: Option<&Path>) -> Vec<PathBuf> {
    let profiles = home
        .into_iter()
        .flat_map(|home| PROFILES.map(|profile| home.join(profile)));

    let mut found = Vec::new();

    for root in core::iter::once(PathBuf::from(SYSTEM)).chain(profiles) {
        if let Ok(path) = root.canonicalize()
            && !found.contains(&path)
        {
            found.push(path);
        }
    }

    found
}

pub fn read(exec: &Context, roots: &[PathBuf]) -> Result<Closure, ClosureError> {
    if roots.is_empty() {
        return Err(ClosureError::NoSystem);
    }

    // A newer Nix wants the format named, and an older one does not know the flag.
    let mut answer = path_info(exec, &["--json", "--json-format", "1"], roots)?;

    if !answer.success() && answer.stderr().contains("--json-format") {
        answer = path_info(exec, &["--json"], roots)?;
    }

    if !answer.success() {
        let last = answer.stderr().trim().lines().next_back();
        return Err(ClosureError::Nix(last.unwrap_or("nix failed").to_owned()));
    }

    let infos: BTreeMap<String, PathInfo> =
        serde_json::from_str(answer.stdout()).map_err(ClosureError::BadAnswer)?;

    Ok(Closure::new(&infos, roots))
}

fn path_info(exec: &Context, format: &[&str], roots: &[PathBuf]) -> Result<Captured, ClosureError> {
    let args = NIX_FEATURES
        .iter()
        .chain(&["path-info", "--recursive"])
        .chain(format)
        .map(OsStr::new)
        .chain([OsStr::new("--")])
        .chain(roots.iter().map(|root| root.as_os_str()));

    exec.run(Invocation::new("nix", args, TIMEOUT).failure(log::Level::Debug))
        .map_err(ClosureError::Run)
}
