//! Every host stays as it is without a setting, or the setting is not removed.

use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_checkup::{Finding, Fix};
use drakeflake_edit::{EditError, ImportedBy, Module};
use drakeflake_flake::{
    ChangedFlake, ChangedText, Effect, FlakeError, Host, Nix, SystemKind, Target, list_hosts,
    list_nodes,
};
use drakeflake_render::OptionName;
use serde_json::{Map, Value};

use super::super::super::ownfiles::{OwnFileError, inside};
use super::super::super::values::evaluate_values;
use super::super::CheckupFailure;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub file: String,
    pub option: OptionName,
    pub imported_by: ImportedBy,
}

pub struct Proof<'a> {
    pub nix: &'a Nix,
    pub target: &'a Target,
    pub dir: &'a Path,
    pub hosts: Vec<Host>,
    pub has_hive: bool,
    pub texts: BTreeMap<String, String>,
}

impl From<OwnFileError> for CheckupFailure {
    fn from(error: OwnFileError) -> Self {
        if let OwnFileError::Flake(error) = error {
            Self::Flake(error)
        } else {
            Self::Unproven(error.to_string())
        }
    }
}

impl Removal {
    pub fn of(file: String, fix: Fix) -> Option<Self> {
        match fix {
            Fix::RemoveSetting {
                option,
                imported_by,
            } => Some(Self {
                file,
                option,
                imported_by,
            }),
            Fix::RemoveInput(_)
            | Fix::Follow {
                parent: _,
                child: _,
                target: _,
            }
            | Fix::DeadCode
            | Fix::Replace(_) => None,
        }
    }

    pub fn into_fix(self) -> (String, Fix) {
        let Self {
            file,
            option,
            imported_by,
        } = self;

        (
            file,
            Fix::RemoveSetting {
                option,
                imported_by,
            },
        )
    }
}

impl<'a> Proof<'a> {
    pub fn new(
        nix: &'a Nix,
        (target, dir): (&'a Target, &'a Path),
        removals: &[Removal],
    ) -> Result<Self, CheckupFailure> {
        let texts = removals
            .iter()
            .map(|removal| {
                let text = inside(dir, Path::new(&removal.file))?.read_own()?;
                Ok((removal.file.clone(), text))
            })
            .collect::<Result<BTreeMap<_, _>, OwnFileError>>()?;

        let (hosts, has_hive) = all_hosts(nix, &target.flake)?;

        Ok(Self {
            nix,
            target,
            dir,
            hosts,
            has_hive,
            texts,
        })
    }

    /// Those of the `wanted` that can go together with the ones in `base`.
    pub fn kept(
        &self,
        base: &[Removal],
        mut wanted: Vec<Removal>,
        notes: &mut Vec<String>,
    ) -> Result<Vec<Removal>, CheckupFailure> {
        let Some(objection) = self.objection(&[base, &wanted].concat())? else {
            return Ok(wanted);
        };

        if let [only] = wanted.as_slice() {
            notes.push(format!(
                "{} in {} stays. {objection}",
                only.option, only.file
            ));
            return Ok(Vec::new());
        }

        let rest = wanted.split_off(wanted.len() / 2);
        let mut kept = self.kept(base, wanted, notes)?;
        let base = [base, &kept].concat();
        kept.extend(self.kept(&base, rest, notes)?);
        Ok(kept)
    }

    /// Why the `removals` do not leave every host as it is.
    fn objection(&self, removals: &[Removal]) -> Result<Option<String>, CheckupFailure> {
        let changes = match self.without(removals) {
            Ok(changes) => changes,
            Err(error) => return Ok(Some(error.to_string())),
        };

        let options: Vec<OptionName> = removals.iter().map(|each| each.option.clone()).collect();
        let flake = ChangedFlake::new(self.nix, self.target, self.dir, &changes)?;
        let effects = flake.effects(self.nix, &self.hosts, &options);
        let mut is_read = false;

        for (host, effect) in self.hosts.iter().zip(effects) {
            let name = &host.name;

            match effect {
                Ok(Effect::None { read }) => {
                    is_read |= *host == loaded_host(self.target)
                        && changes.iter().all(|change| read.contains(&change.file));
                }
                Ok(Effect::Changes) => {
                    return Ok(Some(format!("{name} would change without it.")));
                }
                Ok(Effect::Breaks(error)) => {
                    return Ok(Some(format!(
                        "{name} could not be evaluated without it: {error}"
                    )));
                }
                Err(error) if error.is_cancelled() => return Err(error.into()),
                Err(error) => {
                    return Err(CheckupFailure::Unproven(format!(
                        "{name} can use the file too, but it cannot be evaluated: {error}"
                    )));
                }
            }
        }

        Ok((!is_read).then(|| format!("{} does not read the file.", self.target.host)))
    }

    fn without(&self, removals: &[Removal]) -> Result<Vec<ChangedText>, EditError> {
        let mut changes: BTreeMap<&str, ChangedText> = BTreeMap::new();

        for Removal {
            file,
            option,
            imported_by,
        } in removals
        {
            let before = self.texts.get(file).ok_or(EditError::NotFound)?;

            let change = changes.entry(file).or_insert_with(|| ChangedText {
                file: file.clone(),
                before: before.clone(),
                after: before.clone(),
            });

            change.after = Module::new(&change.after, *imported_by).remove(option)?;
        }

        Ok(changes.into_values().collect())
    }

    /// Leaves out what has another value on the loaded host once the settings are gone. The definitions do not show a
    /// `lib.mkDefault` that the setting wins over.
    pub fn confirmed(&self, findings: Vec<Finding>) -> Result<Vec<Finding>, CheckupFailure> {
        let options: Vec<OptionName> = findings
            .iter()
            .map(|finding| finding.text.as_str().into())
            .collect();

        if options.is_empty() {
            return Ok(findings);
        }

        let before: BTreeMap<OptionName, _> = options
            .iter()
            .cloned()
            .zip(evaluate_values(self.nix, self.target, &options))
            .filter_map(|(option, value)| Some((option, value.ok()?)))
            .collect();

        self.unchanged(findings, &before)
    }

    fn unchanged(
        &self,
        mut findings: Vec<Finding>,
        before: &BTreeMap<OptionName, Value>,
    ) -> Result<Vec<Finding>, CheckupFailure> {
        let removals: Vec<Removal> = findings
            .iter()
            .filter_map(|finding| Removal::of(finding.file.clone(), finding.fix.clone()?))
            .collect();

        let after = match self.without(&removals) {
            Ok(changes) => self.values_with(&changes, &removals),
            Err(error) => {
                log::debug!("a setting cannot be removed: {error}");
                Ok(None)
            }
        };

        if let Some(after) = after? {
            findings.retain(|finding| {
                let value = before.get(finding.text.as_str());
                value.is_some() && value == after.get(&finding.text)
            });

            return Ok(findings);
        }

        if findings.len() < 2 {
            return Ok(Vec::new());
        }

        let rest = findings.split_off(findings.len() / 2);
        let mut kept = self.unchanged(findings, before)?;
        kept.extend(self.unchanged(rest, before)?);
        Ok(kept)
    }

    /// `None` when the loaded host cannot be evaluated with the `changes`.
    fn values_with(
        &self,
        changes: &[ChangedText],
        removals: &[Removal],
    ) -> Result<Option<Map<String, Value>>, FlakeError> {
        let options: Vec<OptionName> = removals.iter().map(|each| each.option.clone()).collect();
        let flake = ChangedFlake::new(self.nix, self.target, self.dir, changes)?;

        match flake.values(self.nix, &loaded_host(self.target), &options) {
            Ok(values) => Ok(Some(values)),
            Err(error) if error.is_cancelled() || error.is_timeout() => Err(error),
            Err(error) => {
                log::debug!("no values without {} settings: {error}", removals.len());
                Ok(None)
            }
        }
    }
}

fn loaded_host(target: &Target) -> Host {
    Host {
        name: target.host.clone(),
        kind: target.kind,
    }
}

/// Every host of the flake, since a host does not always tell that it uses a file.
fn all_hosts(nix: &Nix, flake: &str) -> Result<(Vec<Host>, bool), CheckupFailure> {
    let list = list_hosts(nix, flake)?;

    if !list.complete {
        return Err(CheckupFailure::Unproven(
            "Not every home configuration of the flake can be compared, and it can use the file too."
                .to_owned(),
        ));
    }

    let nodes = list_nodes(nix, flake)?;

    let unknown: Vec<&str> = nodes
        .iter()
        .map(String::as_str)
        .filter(|node| {
            !list
                .hosts
                .iter()
                .any(|host| host.kind == SystemKind::NixOs && host.name.as_str() == *node)
        })
        .collect();

    if unknown.is_empty() {
        Ok((list.hosts, !nodes.is_empty()))
    } else {
        Err(CheckupFailure::Unproven(format!(
            "These nodes of the hive are not in nixosConfigurations, so they cannot be compared: {}",
            unknown.join(", ")
        )))
    }
}
