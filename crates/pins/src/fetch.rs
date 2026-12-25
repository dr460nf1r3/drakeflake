use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_flake::{Nix, Target, pinned_versions};
use drakeflake_pulls::{Github, GithubError, Login, Repo};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Commit, Origin, Pin, SourceHash};
use serde::Deserialize;

use crate::error::PinsError;

const HARDWARE_BRANCH: &str = "master";

#[derive(Debug)]
pub struct Fetched {
    pub pin: Pin,
    /// The unpacked archive in the store.
    pub path: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Prefetched {
    hash: SourceHash,
    store_path: PathBuf,
    locked: Locked,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Locked {
    last_modified: i64,
}

/// The newest commit of the source. Needs no login and counts for no limit.
pub fn newest(nix: &Nix, origin: &Origin) -> Result<Commit, PinsError> {
    let login = Login::anonymous();
    let github = Github::new(nix.context(), &login);

    let tip = |repo: &Repo, branch: &str| {
        github
            .tips(repo, &BTreeSet::from([branch.to_owned()]))?
            .remove(branch)
            .ok_or(GithubError::NotFound)
    };

    Ok(match origin {
        Origin::Pull(number) => github.head(&Repo::nixpkgs(), *number)?,
        Origin::Channel(channel) => tip(&Repo::nixpkgs(), channel.as_str())?,
        Origin::Revision(rev) => rev.clone(),
        Origin::Hardware => tip(&Repo::nixos_hardware(), HARDWARE_BRANCH)?,
    })
}

/// Unpacks the archive the generated file names, whose hash is the one `fetchTarball` checks.
pub fn fetch(
    nix: &Nix,
    target: &Target,
    origin: &Origin,
    rev: Commit,
) -> Result<Fetched, PinsError> {
    let url = origin.archive(&rev);
    let answer = target.run_nix(
        nix,
        ["flake", "prefetch", "--json", "--", &url],
        LONG_TIMEOUT,
    )?;

    let answer: Prefetched = serde_json::from_str(&answer).map_err(PinsError::BadAnswer)?;

    Ok(Fetched {
        pin: Pin {
            rev,
            hash: answer.hash,
            date: answer.locked.last_modified,
        },
        path: answer.store_path,
    })
}

/// Fails when one of the packages is not in the source.
pub fn versions(
    nix: &Nix,
    target: &Target,
    origin: &Origin,
    pin: &Pin,
    attrs: &[&PackageAttr],
) -> Result<BTreeMap<PackageAttr, String>, PinsError> {
    let archive = origin.archive(&pin.rev);

    pinned_versions(nix, target, (&archive, pin.hash.as_str()), attrs)?
        .into_iter()
        .map(|(attr, version)| match version {
            Some(version) => Ok((attr, version)),
            None => Err(PinsError::NoPackage(attr, origin.clone())),
        })
        .collect()
}

#[cfg(test)]
mod tests;
