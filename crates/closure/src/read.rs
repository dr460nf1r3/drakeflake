use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, ExecError, Invocation};
use drakeflake_flake::NIX_FEATURES;
use serde::{Deserialize, Serialize};

use crate::error::ClosureError;
use crate::graph::Closure;

const TIMEOUT: Duration = Duration::from_secs(60);
/// Raised when `PathInfo` keeps more, so that an older file is not taken for a complete one.
const FORMAT: u32 = 2;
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
    /// Only kept for what this machine built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deriver: Option<String>,
    #[serde(default, skip_serializing)]
    pub ultimate: bool,
    /// A download has one, a build has none.
    #[serde(default, skip_serializing)]
    pub ca: Option<String>,
}

#[derive(Deserialize)]
struct Kept {
    format: u32,
    roots: Vec<PathBuf>,
    infos: BTreeMap<String, PathInfo>,
}

#[derive(Serialize)]
struct KeptRef<'a> {
    format: u32,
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

    (kept.format == FORMAT && kept.roots == roots && kept.infos.keys().all(present))
        .then_some(kept.infos)
}

fn keep(file: &Path, roots: &[PathBuf], infos: &BTreeMap<String, PathInfo>) {
    let saved = serde_json::to_string(&KeptRef {
        format: FORMAT,
        roots,
        infos,
    })
    .map_err(std::io::Error::from)
    .and_then(|text| drakeflake_fs::atomic_write(file, &text));

    if let Err(error) = saved {
        log::warn!("cannot write {}: {error}", file.display());
    }
}

fn ask_nix(exec: &Context, roots: &[PathBuf]) -> Result<BTreeMap<String, PathInfo>, ClosureError> {
    let answer = with_json_format(|format| {
        let args = NIX_FEATURES
            .iter()
            .chain(&["path-info", "--recursive"])
            .chain(format)
            .map(OsStr::new)
            .chain([OsStr::new("--")])
            .chain(roots.iter().map(|root| root.as_os_str()));

        exec.run(Invocation::new("nix", args, TIMEOUT).failure(log::Level::Debug))
    })?;

    let mut infos: BTreeMap<String, PathInfo> =
        serde_json::from_str(answer.stdout()).map_err(ClosureError::BadAnswer)?;

    for info in infos.values_mut() {
        if !info.ultimate || info.ca.is_some() {
            info.deriver = None;
        }
    }

    Ok(infos)
}

/// A newer Nix wants the format named, and an older one does not know the flag.
pub fn with_json_format(
    ask: impl Fn(&'static [&'static str]) -> Result<Captured, ExecError>,
) -> Result<Captured, ClosureError> {
    let mut answer = ask(&["--json", "--json-format", "1"])?;

    if !answer.success() && answer.stderr().contains("--json-format") {
        answer = ask(&["--json"])?;
    }

    checked(answer)
}

pub fn checked(answer: Captured) -> Result<Captured, ClosureError> {
    if answer.success() {
        return Ok(answer);
    }

    let last = answer.stderr().trim().lines().next_back();
    Err(ClosureError::Nix(last.unwrap_or("nix failed").to_owned()))
}

#[cfg(test)]
mod tests;
