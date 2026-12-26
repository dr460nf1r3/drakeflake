//! What another flake offers, read without its `nixConfig` and without building anything.

mod origin;
mod reference;

use core::time::Duration;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use origin::Home;
pub use origin::Misplaced;
pub use reference::{BadReference, FlakeReference};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tempfile::NamedTempFile;

use crate::command::{failure, parse_json, run_nix, run_nix_raw};
use crate::error::FlakeError;
use crate::hosts::is_missing_output;
use crate::lock::parse_lock;
use crate::nix::Nix;

/// The first question downloads the flake.
const TIMEOUT: Duration = Duration::from_mins(2);
const NO_CONFIG: &str = "--no-accept-flake-config";

/// For the evaluation of a flake whose author is not trusted.
pub const READ_ONLY: [&str; 5] = [
    "--no-write-lock-file",
    NO_CONFIG,
    "--option",
    "allow-import-from-derivation",
    "false",
];

const OUTPUTS: [&str; 5] = [
    "nixosModules",
    "darwinModules",
    "homeModules",
    "homeManagerModules",
    "overlays",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub reference: FlakeReference,
    pub description: String,
    pub last_modified: Option<i64>,
    pub inputs: Vec<String>,
    /// The outputs with something in them.
    pub outputs: Vec<Output>,
    /// Outputs whose names cannot be evaluated.
    pub unread: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Output {
    pub kind: String,
    pub names: Vec<String>,
}

#[derive(Deserialize)]
struct Metadata {
    #[serde(default)]
    description: Option<String>,
    #[serde(rename = "lastModified")]
    last_modified: Option<i64>,
    /// The address of exactly this revision.
    url: String,
    #[serde(default)]
    path: Option<PathBuf>,
    #[serde(default)]
    locked: Value,
    #[serde(default)]
    locks: Value,
}

pub fn read_offer(nix: &Nix, reference: &FlakeReference) -> Result<Offer, FlakeError> {
    let args = [
        "flake",
        "metadata",
        "--json",
        "--no-write-lock-file",
        NO_CONFIG,
        "--",
        reference.as_str(),
    ];

    let metadata: Metadata = parse_json(&run_nix(nix, None, args, TIMEOUT)?, "flake metadata")?;

    let home = Home {
        reference,
        store_path: metadata.path.as_deref(),
    };

    home.check(&metadata.locked, &metadata.locks)?;

    let lock = lock_file(&metadata.locks)?;

    let inputs = parse_lock(&metadata.locks.to_string())
        .inspect_err(|error| log::debug!("no inputs of {}: {error}", reference.as_str()))
        .unwrap_or_default()
        .into_iter()
        .map(|input| input.name)
        .collect();

    let mut offer = Offer {
        reference: reference.clone(),
        description: metadata.description.unwrap_or_default(),
        last_modified: metadata.last_modified,
        inputs,
        outputs: Vec::new(),
        unread: Vec::new(),
    };

    let packages = format!("packages.{}", platform());

    for kind in OUTPUTS.into_iter().chain([packages.as_str()]) {
        match names(nix, &metadata.url, lock.path(), kind) {
            Ok(names) if names.is_empty() => {}
            Ok(names) => offer.outputs.push(Output {
                kind: kind.to_owned(),
                names,
            }),
            Err(error) if error.is_cancelled() || error.is_timeout() => return Err(error),
            Err(error) => {
                log::info!("cannot read {kind} of {}: {error}", reference.as_str());
                offer.unread.push(kind.to_owned());
            }
        }
    }

    Ok(offer)
}

/// Without it, Nix could lock an input again and evaluate another one than the one that was checked.
fn lock_file(locks: &Value) -> Result<NamedTempFile, FlakeError> {
    let mut file = NamedTempFile::new().map_err(FlakeError::Temporary)?;

    file.write_all(locks.to_string().as_bytes())
        .map_err(FlakeError::Temporary)?;

    Ok(file)
}

fn names(nix: &Nix, url: &str, lock: &Path, kind: &str) -> Result<Vec<String>, FlakeError> {
    let installable = format!("{url}#{kind}");

    let args = ["eval", "--json"]
        .into_iter()
        .chain(READ_ONLY)
        .chain([
            "--no-update-lock-file",
            "--apply",
            "builtins.attrNames",
            "--reference-lock-file",
        ])
        .map(OsStr::new)
        .chain([lock.as_os_str(), OsStr::new("--"), OsStr::new(&installable)]);

    let captured = run_nix_raw(nix, None, args, TIMEOUT, log::Level::Debug)?;

    if captured.success() {
        parse_json(captured.stdout(), "output names")
    } else if is_missing_output(captured.stderr(), kind) {
        Ok(Vec::new())
    } else {
        Err(failure(captured.stderr()))
    }
}

#[must_use = "only names the platform"]
pub fn platform() -> String {
    let system = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };

    format!("{}-{system}", std::env::consts::ARCH)
}

#[cfg(test)]
mod tests;
