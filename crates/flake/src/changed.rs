//! A flake as it is and with other texts in some of its files, without a change to the flake itself.
//!
//! Both are evaluated from one copy, in which such a file holds both texts and picks one. So the copy has the same
//! store path either way, and a system that names the source of its flake stays comparable.

use std::collections::BTreeSet;
use std::io;
use std::io::Write as _;
use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{OptionName, render_string, split_option_name};
use serde::Deserialize;
use serde_json::{Map, Value};
use tempfile::{NamedTempFile, TempDir};

use crate::command::{failure, json_arg, parse_json, run_nix_raw};
use crate::error::FlakeError;
use crate::expr::{CHANGED, VALUES, resolve};
use crate::flake_target::{Target, flake_ref, source_prefix, validate_flake};
use crate::hosts::Host;
use crate::nix::Nix;
use crate::options::WantedOption;
use crate::parallel::par_map;
use crate::pool::{eval_jobs, with_eval_slot};
use crate::tree::OptionSource;

const SWITCH: &str = "drakeflake-changed";
const READ: &str = "drakeflake reads ";
const COPY: &str = "source";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedText {
    /// Relative to the flake folder.
    pub file: String,
    pub before: String,
    pub after: String,
}

pub struct ChangedFlake {
    folder: TempDir,
    target: Target,
    prefix: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    /// Neither the system nor an option differs. The host reads these of the changed files.
    None {
        read: BTreeSet<String>,
    },
    Changes,
    /// The host evaluates only without the change.
    Breaks(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Version {
    Original,
    Changed,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Outcome {
    values: Map<String, Value>,
    system: Option<String>,
}

#[derive(Deserialize)]
struct Prefetched {
    #[serde(rename = "storePath")]
    store_path: String,
}

impl ChangedFlake {
    pub fn new(
        nix: &Nix,
        target: &Target,
        dir: &Path,
        changes: &[ChangedText],
    ) -> Result<Self, FlakeError> {
        validate_flake(&target.flake)?;

        let args = ["flake", "prefetch", "--json", target.flake.trim()];
        let answer = target.run_nix(nix, args, LONG_TIMEOUT)?;
        let source: Prefetched = parse_json(&answer, "flake prefetch")?;

        let folder = tempfile::tempdir().map_err(FlakeError::Temporary)?;
        let copy = folder.path().join(COPY);
        copy_folder(Path::new(&source.store_path), &copy).map_err(FlakeError::Temporary)?;

        let prefix = source_prefix(dir);
        let root = copy.join(&prefix);

        for change in changes {
            switch(&root, change)?;
        }

        Ok(Self {
            folder,
            target: target.clone(),
            prefix: if prefix.as_os_str().is_empty() {
                String::new()
            } else {
                format!("/{}", prefix.display())
            },
        })
    }

    /// The values of `options` with the change.
    pub fn values(
        &self,
        nix: &Nix,
        host: &Host,
        options: &[OptionName],
    ) -> Result<Map<String, Value>, FlakeError> {
        let (outcome, _) = self.evaluate(nix, host, options, (Version::Changed, "null"))?;
        Ok(outcome.values)
    }

    /// What the change does to the system of each host and to its `options`, in the order of `hosts`.
    ///
    /// An error is about a host that does not evaluate without the change either.
    #[must_use = "only evaluates the hosts"]
    pub fn effects(
        &self,
        nix: &Nix,
        hosts: &[Host],
        options: &[OptionName],
    ) -> Vec<Result<Effect, FlakeError>> {
        let workers = nix.child().workers(hosts.len());
        let items = hosts.iter().zip(workers).collect();

        par_map(items, eval_jobs(), |_, (host, worker)| {
            self.effect(&worker, host, options)
        })
    }

    fn effect(&self, nix: &Nix, host: &Host, options: &[OptionName]) -> Result<Effect, FlakeError> {
        let system = format!(
            "builtins.unsafeDiscardStringContext sys{}.drvPath",
            host.kind.build_attr()
        );

        let evaluate = |version| self.evaluate(nix, host, options, (version, &system));

        let (changed, read) = match evaluate(Version::Changed) {
            Ok(answer) => answer,
            Err(error) if error.is_cancelled() || error.is_timeout() => return Err(error),
            Err(error) => {
                evaluate(Version::Original)?;
                return Ok(Effect::Breaks(error.to_string()));
            }
        };

        if read.is_empty() || evaluate(Version::Original)?.0 == changed {
            Ok(Effect::None { read })
        } else {
            Ok(Effect::Changes)
        }
    }

    fn evaluate(
        &self,
        nix: &Nix,
        host: &Host,
        options: &[OptionName],
        (version, system): (Version, &str),
    ) -> Result<(Outcome, BTreeSet<String>), FlakeError> {
        let file = self.expression(host, options, system)?;
        let path = file.path().to_string_lossy();
        let switch = format!("{SWITCH}=/");
        let mut args = vec!["eval", "--json", "--file", &path];

        if version == Version::Changed {
            args.extend(["-I", &switch]);
        }

        let dir = self.target.local_dir();
        let answer = with_eval_slot(nix, || {
            run_nix_raw(nix, dir.as_deref(), args, LONG_TIMEOUT, log::Level::Debug)
        })??;

        if !answer.success() {
            return Err(failure(answer.stderr()));
        }

        let read = answer
            .stderr()
            .lines()
            .filter_map(|line| line.strip_prefix("trace: ")?.strip_prefix(READ))
            .map(str::to_owned)
            .collect();

        Ok((parse_json(answer.stdout(), "changed flake")?, read))
    }

    fn expression(
        &self,
        host: &Host,
        options: &[OptionName],
        system: &str,
    ) -> Result<NamedTempFile, FlakeError> {
        let wanted: Vec<WantedOption> = options
            .iter()
            .map(|name| WantedOption::new(name.as_str(), split_option_name(name.as_str())))
            .collect();

        let copy = self.folder.path().join(COPY);

        let text = OptionSource::System.specialise(
            CHANGED,
            &[
                ("__FLAKE__", &render_string(&flake_ref(&self.target.flake))),
                ("__COPY__", &render_string(&copy.to_string_lossy())),
                ("__PREFIX__", &render_string(&self.prefix)),
                ("__KIND__", host.kind.attr()),
                ("__HOST__", &render_string(host.name.as_str())),
                ("__VALUES__", &resolve(VALUES)?),
                ("__WANTED__", &json_arg(&wanted)?),
                ("__SYSTEM__", system),
            ],
        )?;

        let mut file = NamedTempFile::new_in(self.folder.path()).map_err(FlakeError::Temporary)?;

        file.write_all(text.as_bytes())
            .map_err(FlakeError::Temporary)?;
        Ok(file)
    }
}

/// Both texts stay in the place of the file, so a relative path leads to the same file from either.
fn switch(root: &Path, change: &ChangedText) -> Result<(), FlakeError> {
    let path = root.join(&change.file);

    if std::fs::read_to_string(&path).ok().as_deref() != Some(change.before.as_str()) {
        return Err(FlakeError::NotInSource(change.file.clone()));
    }

    let read = render_string(&format!("{READ}{}", change.file));
    let text = format!(
        "builtins.trace {read} (if builtins.any (entry: entry.prefix == \"{SWITCH}\") builtins.nixPath then (\n{}\n) else (\n{}\n))\n",
        change.after, change.before
    );

    // A file of the store is read-only.
    std::fs::remove_file(&path)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(FlakeError::Temporary)
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;

    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let copy = to.join(entry.file_name());

        if kind.is_dir() {
            copy_folder(&entry.path(), &copy)?;
        } else if kind.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(entry.path())?, copy)?;
        } else {
            std::fs::copy(entry.path(), copy)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
