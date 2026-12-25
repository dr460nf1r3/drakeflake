use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::SHORT_TIMEOUT;
use drakeflake_render::HostName;
use serde::{Deserialize, Serialize};

use crate::command::{failure, parse_json, run_nix, run_nix_raw};
use crate::error::FlakeError;
use crate::expr::EVAL_VERSION;
use crate::flake_target::{SystemKind, Target, local_flake_dir, validate_flake, validate_host};
use crate::hive::HIVE_OUTPUT;
use crate::nix::Nix;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Host {
    pub name: HostName,
    pub kind: SystemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostList {
    pub hosts: Vec<Host>,
    /// `false` when home configurations fail to evaluate or have no usable name.
    pub complete: bool,
}

#[derive(Debug, Default)]
struct HostNames {
    nixos: Vec<String>,
    darwin: Vec<String>,
    homes: Vec<String>,
}

impl HostNames {
    /// The `native` kind first, so a name declared under both resolves to the host that can be activated here.
    fn into_hosts(self, native: SystemKind) -> Vec<Host> {
        let nixos = self.nixos.into_iter().map(|name| Host {
            name: name.into(),
            kind: SystemKind::NixOs,
        });

        let darwin = self.darwin.into_iter().map(|name| Host {
            name: name.into(),
            kind: SystemKind::Darwin,
        });

        let homes = self.homes.into_iter().map(|name| Host {
            name: name.into(),
            kind: SystemKind::Home,
        });

        match native {
            SystemKind::NixOs | SystemKind::Home => nixos.chain(darwin).chain(homes).collect(),
            SystemKind::Darwin => darwin.chain(nixos).chain(homes).collect(),
        }
    }
}

#[derive(Deserialize)]
struct Metadata {
    locked: Locked,
    fingerprint: Option<String>,
}

#[derive(Deserialize)]
struct Locked {
    #[serde(rename = "narHash")]
    nar_hash: Option<String>,
}

#[derive(Deserialize)]
struct Prefetched {
    hash: String,
}

/// Changes with the content of the flake.
pub fn content_hash(nix: &Nix, target: &Target) -> Result<String, FlakeError> {
    validate_flake(&target.flake)?;

    let cwd = target.local_dir();
    let ask = |command| {
        run_nix(
            nix,
            cwd.as_deref(),
            ["flake", command, "--json", target.flake.trim()],
            SHORT_TIMEOUT,
        )
    };

    let metadata: Metadata = parse_json(&ask("metadata")?, "flake metadata")?;

    // Determinate Nix with `lazy-trees` prints no `narHash`, and no fingerprint for a folder without git.
    if let Some(hash) = metadata.locked.nar_hash.or(metadata.fingerprint) {
        return Ok(hash);
    }

    let prefetched: Prefetched = parse_json(&ask("prefetch")?, "flake prefetch")?;
    Ok(prefetched.hash)
}

pub fn fingerprint(nix: &Nix, target: &Target) -> Result<String, FlakeError> {
    validate_host(target.host.as_str())?;
    let hash = content_hash(nix, target)?;

    fingerprint_from(nix, target, &hash)
}

pub fn fingerprint_from(nix: &Nix, target: &Target, hash: &str) -> Result<String, FlakeError> {
    validate_host(target.host.as_str())?;

    let worktree = worktree_state(nix, target);
    let fingerprint = format!(
        "{hash} {worktree} {}:{} v{EVAL_VERSION}",
        target.kind.as_str(),
        target.host
    );

    log::debug!("fingerprint of {}: {fingerprint}", target.flake.trim());
    Ok(fingerprint)
}

/// `hash` ignores uncommitted edits, so the content of tracked edits is hashed too.
fn worktree_state(nix: &Nix, target: &Target) -> String {
    let Some(dir) = target.local_dir() else {
        return String::new();
    };

    // Nix never sees untracked files, so only tracked edits may change the fingerprint.
    let diffed = nix.context().probe(
        "git",
        [
            OsStr::new("-C"),
            dir.as_os_str(),
            OsStr::new("diff"),
            OsStr::new("--no-ext-diff"),
            // A textconv filter can decrypt secrets.
            OsStr::new("--no-textconv"),
            OsStr::new("--no-color"),
            OsStr::new("--binary"),
            OsStr::new("HEAD"),
        ],
        SHORT_TIMEOUT,
    );

    match diffed {
        Ok(captured) if captured.success() => {
            drakeflake_fs::fnv1a_hex(captured.stdout().as_bytes())
        }
        Ok(captured) => {
            log::debug!(
                "no worktree state for {}: {}",
                dir.display(),
                captured.stderr().trim()
            );
            String::new()
        }
        Err(error) => {
            log::debug!("no worktree state for {}: {error}", dir.display());
            String::new()
        }
    }
}

pub fn list_hosts(nix: &Nix, flake: &str) -> Result<HostList, FlakeError> {
    validate_flake(flake)?;

    let cwd = local_flake_dir(flake);
    let (nixos, darwin, homes) = std::thread::scope(|scope| {
        let names = |kind: SystemKind| attr_names(nix, flake, kind.attr(), cwd.as_deref());

        let darwin = scope.spawn(move || names(SystemKind::Darwin));
        let homes = scope.spawn(move || names(SystemKind::Home));
        let nixos = names(SystemKind::NixOs);

        (
            nixos,
            darwin
                .join()
                .unwrap_or(Err(FlakeError::ThreadCrashed("the host listing thread"))),
            homes.join().ok().and_then(Result::ok),
        )
    });

    let homes = homes.map(|all| (all.len(), usable(all)));
    let complete = homes
        .as_ref()
        .is_some_and(|(all, usable)| *all == usable.len());

    let names = HostNames {
        nixos: nixos?,
        darwin: darwin?,
        homes: homes.map(|(_, usable)| usable).unwrap_or_default(),
    };

    let hosts = names.into_hosts(SystemKind::native());

    let summary = hosts
        .iter()
        .map(|host| format!("{}:{}", host.kind.as_str(), host.name))
        .collect::<Vec<_>>()
        .join(", ");

    log::debug!("{} declares hosts: {summary}", flake.trim());
    Ok(HostList { hosts, complete })
}

/// The nodes of the hive. Empty for a flake without one.
pub fn list_nodes(nix: &Nix, flake: &str) -> Result<Vec<String>, FlakeError> {
    validate_flake(flake)?;
    let nodes = format!("{HIVE_OUTPUT}.nodes");
    attr_names(nix, flake, &nodes, local_flake_dir(flake).as_deref())
}

/// Such a name can come from any flake and ends up on the command line of nh.
fn usable(homes: Vec<String>) -> Vec<String> {
    homes
        .into_iter()
        .filter(|name| {
            let usable = !name.starts_with('-') && validate_host(name).is_ok();

            if !usable {
                log::warn!("the home configuration {name:?} is not offered because of its name");
            }

            usable
        })
        .collect()
}

fn attr_names(
    nix: &Nix,
    flake: &str,
    attr: &str,
    cwd: Option<&Path>,
) -> Result<Vec<String>, FlakeError> {
    let installable = format!("{}#{attr}", flake.trim());

    let captured = run_nix_raw(
        nix,
        cwd,
        [
            "eval",
            "--json",
            &installable,
            "--apply",
            "builtins.attrNames",
        ],
        SHORT_TIMEOUT,
        log::Level::Debug,
    )?;

    if captured.success() {
        return parse_json(captured.stdout(), "host list");
    }

    if is_missing_output(captured.stderr(), attr) {
        log::debug!("{} has no {attr}", flake.trim());
        return Ok(Vec::new());
    }

    let error = failure(captured.stderr());
    log::warn!("listing {attr} of {} failed: {error}", flake.trim());
    Err(error)
}

/// Nix has no exit status for this, so only exact complaints count.
pub fn is_missing_output(stderr: &str, attr: &str) -> bool {
    let quoted = format!("'{attr}'");

    stderr.lines().any(|line| {
        line.contains(&quoted)
            && (line.contains("does not provide attribute")
                || line.contains(&format!("{quoted} missing")))
    })
}

#[cfg(test)]
mod tests;
