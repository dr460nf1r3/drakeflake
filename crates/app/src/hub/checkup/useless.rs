//! The search for settings of the user without effect, and the fixes that take them out.

mod proof;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use drakeflake_checkup::{Finding, Fix, Kind, SourceFile, candidates, useless_findings};
use drakeflake_exec::CancelToken;
use drakeflake_flake::{Nix, Target, set_options};
use drakeflake_plan::has_generated_header;
use proof::{Proof, Removal};

use super::super::Hub;
use super::super::changeset::{Affects, FileChange, inside};
use super::super::editor::local_copy;
use super::{CheckupFailure, CheckupMsg, local_target, sources};

const HIVE_NOTE: &str = "The hive was not compared. Its nodes count as the hosts of the same name.";

/// Fixes that leave every host as it is, and the texts that were compared.
#[derive(Debug, Default)]
pub(super) struct Proven {
    pub fixes: Vec<(String, Fix)>,
    pub texts: BTreeMap<String, String>,
}

pub fn find(hub: &Arc<Hub>) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("useless-settings", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("useless-settings", "Looking for settings without effect…");

        let result = local_target(hub)
            .and_then(|(target, dir)| found(nix, &target, &dir))
            .inspect_err(|error| log::warn!("no search for settings without effect: {error}"));

        hub.post_about_target(epoch, |mail| mail.checkup.post(CheckupMsg::Useless(result)));
    })
}

fn found(nix: &Nix, target: &Target, dir: &Path) -> Result<Vec<Finding>, CheckupFailure> {
    let files: Vec<SourceFile> = sources(nix.context(), dir)
        .into_iter()
        .filter(|file| !has_generated_header(&file.text))
        .collect();

    let candidates = candidates(&files);

    let wanted: BTreeSet<Vec<String>> = candidates
        .iter()
        .map(|candidate| candidate.loc.clone())
        .collect();

    if wanted.is_empty() {
        return Ok(Vec::new());
    }

    let options = set_options(nix, target, &wanted.into_iter().collect::<Vec<_>>())?;
    let root = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());

    let findings = useless_findings(&files, &candidates, &options, |file| {
        let local = local_copy(file, &root)?.canonicalize().ok()?;
        Some(local.strip_prefix(&root).ok()?.to_str()?.to_owned())
    });

    let search = Proof {
        nix,
        target,
        dir,
        hosts: Vec::new(),
        has_hive: false,
        texts: files
            .into_iter()
            .map(|file| (file.name, file.text))
            .collect(),
    };

    let mut findings = search.confirmed(findings)?;

    for finding in &mut findings {
        refuse_unwritable(dir, finding);
    }

    Ok(findings)
}

/// The `fixes` without the settings that some host needs after all. `notes` says why those stay.
pub(super) fn proven(
    hub: &Hub,
    nix: &Nix,
    (target, dir): (&Target, &Path),
    fixes: Vec<(String, Fix)>,
    notes: &mut Vec<String>,
) -> Result<Proven, CheckupFailure> {
    let (removals, mut others): (Vec<_>, Vec<_>) = fixes.into_iter().partition(|(_, fix)| {
        matches!(
            fix,
            Fix::RemoveSetting {
                option: _,
                imported_by: _
            }
        )
    });

    let removals: Vec<Removal> = removals
        .into_iter()
        .filter_map(|(file, fix)| Removal::of(file, fix))
        .collect();

    if removals.is_empty() {
        return Ok(Proven {
            fixes: others,
            ..Proven::default()
        });
    }

    let _activity = hub.console().activity(
        "useless-settings",
        "Checking that every host stays the same…",
    );

    let mut texts = BTreeMap::new();

    let kept = Proof::new(nix, (target, dir), &removals).and_then(|proof| {
        let kept = proof.kept(&[], removals, notes)?;

        if proof.has_hive && !kept.is_empty() {
            notes.push(HIVE_NOTE.to_owned());
        }

        texts = proof.texts;
        Ok(kept)
    });

    match kept {
        Ok(kept) => others.extend(kept.into_iter().map(Removal::into_fix)),
        Err(error) if error.is_cancelled() => return Err(error),
        Err(error) => notes.push(format!("No setting is removed. {error}")),
    }

    for note in &*notes {
        hub.console().log(note.clone());
    }

    if others.is_empty() {
        Err(CheckupFailure::Unproven(notes.join("\n")))
    } else {
        Ok(Proven {
            fixes: others,
            texts,
        })
    }
}

/// Only a removed setting names what changes.
pub(super) fn affects(fixes: &[(String, Fix)]) -> Affects {
    fixes
        .iter()
        .map(|(_, fix)| match fix {
            Fix::RemoveSetting {
                option,
                imported_by: _,
            } => Some(option.clone()),
            Fix::RemoveInput(_)
            | Fix::Follow {
                parent: _,
                child: _,
                target: _,
            }
            | Fix::DeadCode
            | Fix::Replace(_) => None,
        })
        .collect::<Option<Vec<_>>>()
        .map_or(Affects::Anything, Affects::Options)
}

/// The evaluation takes long enough to edit a file.
pub(super) fn check_unedited(
    texts: &BTreeMap<String, String>,
    changes: &[FileChange],
) -> Result<(), CheckupFailure> {
    let edited = changes.iter().find(|change| {
        texts
            .get(&change.file)
            .is_some_and(|text| *text != change.before)
    });

    edited.map_or(Ok(()), |change| {
        Err(CheckupFailure::Unproven(format!(
            "{} was edited during the check. Try again.",
            change.file
        )))
    })
}

fn refuse_unwritable(dir: &Path, finding: &mut Finding) {
    if let (Err(error), Kind::Useless(useless)) =
        (inside(dir, Path::new(&finding.file)), &mut finding.kind)
    {
        useless.refusal = Some(error.to_string());
        finding.fix = None;
    }
}

#[cfg(test)]
mod tests;
