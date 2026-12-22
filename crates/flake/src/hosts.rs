use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::{Context, SHORT_TIMEOUT};
use drakeflake_render::HostName;
use serde::{Deserialize, Serialize};

use crate::command::{failure, parse_json, run_nix, run_nix_raw};
use crate::error::FlakeError;
use crate::expr::EVAL_VERSION;
use crate::flake_target::{SystemKind, Target, local_flake_dir, validate_flake, validate_host};
use crate::nix::Nix;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Host {
    pub name: HostName,
    pub kind: SystemKind,
}

#[derive(Debug, Default)]
struct HostNames {
    nixos: Vec<String>,
    darwin: Vec<String>,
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

        match native {
            SystemKind::NixOs => nixos.chain(darwin).collect(),
            SystemKind::Darwin => darwin.chain(nixos).collect(),
        }
    }
}

#[derive(Deserialize)]
struct Metadata {
    locked: Locked,
}

#[derive(Deserialize)]
struct Locked {
    #[serde(rename = "narHash")]
    nar_hash: Option<String>,
}

pub fn locked_nar_hash(nix: &Nix, target: &Target) -> Result<String, FlakeError> {
    validate_flake(&target.flake)?;

    let stdout = run_nix(
        nix,
        target.local_dir().as_deref(),
        ["flake", "metadata", "--json", target.flake.trim()],
        SHORT_TIMEOUT,
    )?;

    nar_hash_of(&stdout)
}

fn nar_hash_of(stdout: &str) -> Result<String, FlakeError> {
    let metadata: Metadata = parse_json(stdout, "flake metadata")?;

    metadata.locked.nar_hash.ok_or(FlakeError::NoContentHash)
}

pub fn fingerprint(nix: &Nix, target: &Target) -> Result<String, FlakeError> {
    validate_host(target.host.as_str())?;
    let nar_hash = locked_nar_hash(nix, target)?;

    fingerprint_from(nix, target, &nar_hash)
}

pub fn fingerprint_from(nix: &Nix, target: &Target, nar_hash: &str) -> Result<String, FlakeError> {
    validate_host(target.host.as_str())?;

    let worktree = worktree_state(nix, target);
    let fingerprint = format!(
        "{nar_hash} {worktree} {}:{} v{EVAL_VERSION}",
        target.kind.as_str(),
        target.host
    );

    log::debug!("fingerprint of {}: {fingerprint}", target.flake.trim());
    Ok(fingerprint)
}

/// `narHash` ignores uncommitted edits, so the content of tracked edits is hashed too.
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

pub fn list_hosts(nix: &Nix, flake: &str) -> Result<Vec<Host>, FlakeError> {
    validate_flake(flake)?;

    let cwd = local_flake_dir(flake);
    let (nixos, darwin) = std::thread::scope(|scope| {
        let names = |kind: SystemKind| attr_names(nix, flake, kind.attr(), cwd.as_deref());

        let darwin = scope.spawn(move || names(SystemKind::Darwin));
        let nixos = names(SystemKind::NixOs);

        (
            nixos,
            darwin
                .join()
                .unwrap_or(Err(FlakeError::ThreadCrashed("the host listing thread"))),
        )
    });

    let names = HostNames {
        nixos: nixos?,
        darwin: darwin?,
    };

    let hosts = names.into_hosts(SystemKind::native());

    let summary = hosts
        .iter()
        .map(|host| format!("{}:{}", host.kind.as_str(), host.name))
        .collect::<Vec<_>>()
        .join(", ");

    log::debug!("{} declares hosts: {summary}", flake.trim());
    Ok(hosts)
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

#[must_use = "only reads the host name"]
pub fn local_hostname(context: &Context) -> Option<String> {
    let clean = |text: String| Some(text.trim().to_owned()).filter(|host| !host.is_empty());

    std::fs::read_to_string("/etc/hostname")
        .ok()
        .and_then(clean)
        .or_else(|| std::env::var("HOSTNAME").ok().and_then(clean))
        .or_else(|| macos_hostname(context).and_then(clean))
}

pub fn choose_host(
    hosts: &[Host],
    preferred: Option<&str>,
    local: Option<&str>,
) -> Result<Host, FlakeError> {
    let declared = |name: &str| hosts.iter().find(|host| host.name == name).cloned();

    if let Some(wanted) = preferred.filter(|name| !name.is_empty()) {
        return declared(wanted).ok_or_else(|| FlakeError::HostNotDeclared {
            host: wanted.into(),
            found: host_names(hosts),
        });
    }

    if let Some(local) = local.and_then(declared) {
        log::debug!(
            "no host configured. Using this machine's host {}",
            local.name
        );
        return Ok(local);
    }

    match hosts {
        [] => Err(FlakeError::NoHostsDeclared),
        [only] => {
            log::debug!(
                "no host configured. Using the only declared host {}",
                only.name
            );
            Ok(only.clone())
        }
        _ => Err(FlakeError::SeveralHosts(host_names(hosts))),
    }
}

fn host_names(hosts: &[Host]) -> String {
    hosts
        .iter()
        .map(|host| host.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// macOS has neither `/etc/hostname` nor `HOSTNAME` set by default.
#[cfg(target_os = "macos")]
fn macos_hostname(context: &Context) -> Option<String> {
    context
        .probe("scutil", ["--get", "LocalHostName"], SHORT_TIMEOUT)
        .ok()
        .filter(|captured| captured.success() && captured.raw_stdout().is_none())
        .map(drakeflake_exec::Captured::into_stdout)
}

#[cfg(not(target_os = "macos"))]
const fn macos_hostname(_context: &Context) -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
