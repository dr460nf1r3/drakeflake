use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, Invocation};
use drakeflake_flake::NIX_FEATURES;
use serde::{Deserialize, Serialize};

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

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    pub nar_size: u64,
    pub references: Vec<String>,
}

#[derive(Deserialize)]
struct Kept {
    roots: Vec<PathBuf>,
    infos: BTreeMap<String, PathInfo>,
}

#[derive(Serialize)]
struct KeptRef<'a> {
    roots: &'a [PathBuf],
    infos: &'a BTreeMap<String, PathInfo>,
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

/// `file` keeps the answer of Nix, which never changes for the same store paths.
pub fn read(
    exec: &Context,
    roots: &[PathBuf],
    file: Option<&Path>,
) -> Result<Closure, ClosureError> {
    if roots.is_empty() {
        return Err(ClosureError::NoSystem);
    }

    if let Some(infos) = file.and_then(|file| kept(file, roots)) {
        log::debug!("{} store paths from the cache", infos.len());
        return Ok(Closure::new(&infos, roots));
    }

    let infos = ask_nix(exec, roots)?;

    if let Some(file) = file {
        keep(file, roots, &infos);
    }

    Ok(Closure::new(&infos, roots))
}

/// `None` as soon as one path is gone from the store.
fn kept(file: &Path, roots: &[PathBuf]) -> Option<BTreeMap<String, PathInfo>> {
    let text = std::fs::read_to_string(file).ok()?;

    let kept: Kept = serde_json::from_str(&text)
        .inspect_err(|error| log::warn!("ignoring {}: {error}", file.display()))
        .ok()?;

    let present = |path: &String| Path::new(path).symlink_metadata().is_ok();

    (kept.roots == roots && kept.infos.keys().all(present)).then_some(kept.infos)
}

fn keep(file: &Path, roots: &[PathBuf], infos: &BTreeMap<String, PathInfo>) {
    let saved = serde_json::to_string(&KeptRef { roots, infos })
        .map_err(std::io::Error::from)
        .and_then(|text| drakeflake_fs::atomic_write(file, &text));

    if let Err(error) = saved {
        log::warn!("cannot write {}: {error}", file.display());
    }
}

fn ask_nix(exec: &Context, roots: &[PathBuf]) -> Result<BTreeMap<String, PathInfo>, ClosureError> {
    // A newer Nix wants the format named, and an older one does not know the flag.
    let mut answer = path_info(exec, &["--json", "--json-format", "1"], roots)?;

    if !answer.success() && answer.stderr().contains("--json-format") {
        answer = path_info(exec, &["--json"], roots)?;
    }

    if !answer.success() {
        let last = answer.stderr().trim().lines().next_back();
        return Err(ClosureError::Nix(last.unwrap_or("nix failed").to_owned()));
    }

    serde_json::from_str(answer.stdout()).map_err(ClosureError::BadAnswer)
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

#[cfg(test)]
mod tests;
