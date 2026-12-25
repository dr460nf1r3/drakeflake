use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_checkup::diff;
use drakeflake_edit::{EditError, name_in};
use drakeflake_exec::Context;
use drakeflake_flake::{Nix, Target, TypeCheck, check_value};
use drakeflake_render::{OptionName, render_value};
use drakeflake_validate::{OptionType, parse_input};

use super::super::checkup::FileChange;
use super::super::{Hub, HubError};
use super::error::OwnFileError;
use super::hosts::Imports;
use super::place::inside;
use super::verdict::{Check, Expected, unchanged};
use super::{OwnOption, OwnPlan, Renaming, flake_folder};

pub struct Edited {
    pub before: String,
    pub after: String,
}

pub fn target_of(hub: &Hub) -> Result<Target, HubError> {
    hub.target().ok_or(HubError::NoTarget)
}

/// Checked by Nix itself before it is offered.
pub fn file_change(
    exec: &Context,
    file: String,
    before: String,
    after: String,
) -> Result<FileChange, OwnFileError> {
    if before == after {
        return Err(OwnFileError::SameValue);
    }

    drakeflake_file::check_syntax(exec, &after).map_err(OwnFileError::other)?;

    Ok(FileChange {
        diff: diff(exec, &before, &after)?,
        file,
        before,
        after,
    })
}

pub fn change(
    hub: &Hub,
    nix: &Nix,
    option: &OwnOption,
    file: &Path,
    input: &str,
) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let file = inside(&dir, file)?;
    let before = file.read_own()?;
    let name = name_in(&before, &option.name).ok_or(EditError::NotFound)?;

    let ty = OptionType::from(option.type_name.as_str());
    let value = parse_input(&ty, input).map_err(OwnFileError::other)?;
    let text = render_value(&value);
    let after = drakeflake_edit::replace(&before, &name, &text)?;
    let own = file_change(nix.context(), file.name, before, after)?;

    let mut notes = Vec::new();

    let expected = match check_value(nix, &target, &option.name, &text) {
        Ok(TypeCheck::Valid | TypeCheck::Unknown) => Expected::written(&value, ty.merges()),
        Ok(TypeCheck::Invalid(wanted)) => return Err(OwnFileError::WrongType(wanted)),
        Ok(TypeCheck::Failed(reason)) => return Err(OwnFileError::CheckFailed(reason)),
        Err(error) if error.is_cancelled() => return Err(error.into()),
        Err(error) => {
            notes.push(format!("The value was not checked: {error}"));
            Expected::WasBroken
        }
    };

    Ok(OwnPlan {
        hosts: vec![Imports::read(hub, nix, &target, &dir)?.of(&own.file)],
        own: vec![own],
        handover: None,
        notes,
        checks: vec![Check {
            option: option.name.clone(),
            expected,
        }],
        touched: vec![option.name.clone()],
    })
}

/// What cannot be renamed is left out and named.
pub fn rename(hub: &Hub, nix: &Nix, renamings: &[Renaming]) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let mut files: BTreeMap<String, Edited> = BTreeMap::new();
    let mut renamed: Vec<&Renaming> = Vec::new();
    let mut notes = Vec::new();

    for renaming in renamings {
        match rename_one(&dir, &mut files, renaming) {
            Ok(()) => renamed.push(renaming),
            Err(error) => notes.push(format!(
                "{} in {} stays: {error}",
                renaming.from,
                super::shown_name(&dir, &renaming.file)
            )),
        }
    }

    if renamed.is_empty() {
        return Err(OwnFileError::Nothing(notes.join("\n")));
    }

    let own = files
        .into_iter()
        .filter(|(_, edited)| edited.before != edited.after)
        .map(|(file, Edited { before, after })| file_change(nix.context(), file, before, after))
        .collect::<Result<Vec<_>, _>>()?;

    let mut wanted: Vec<OptionName> = renamed.iter().map(|each| each.to.clone()).collect();
    wanted.sort();
    wanted.dedup();

    let imports = Imports::read(hub, nix, &target, &dir)?;

    Ok(OwnPlan {
        hosts: own.iter().map(|change| imports.of(&change.file)).collect(),
        own,
        handover: None,
        notes,
        checks: unchanged(nix, &target, wanted),
        touched: renamed
            .into_iter()
            .flat_map(|each| [each.from.clone(), each.to.clone()])
            .collect(),
    })
}

fn rename_one(
    dir: &Path,
    files: &mut BTreeMap<String, Edited>,
    renaming: &Renaming,
) -> Result<(), OwnFileError> {
    let file = inside(dir, &renaming.file)?;

    if !files.contains_key(&file.name) {
        let before = file.read_own()?;

        files.insert(
            file.name.clone(),
            Edited {
                after: before.clone(),
                before,
            },
        );
    }

    let Some(edited) = files.get_mut(&file.name) else {
        return Ok(());
    };

    let from = name_in(&edited.after, &renaming.from).ok_or(EditError::NotFound)?;

    let to = renaming
        .from
        .as_str()
        .strip_suffix(from.as_str())
        .and_then(|user| renaming.to.as_str().strip_prefix(user))
        .ok_or(EditError::NoSharedSet)?;

    edited.after = drakeflake_edit::rename(&edited.after, &from, &OptionName::from(to))?;
    Ok(())
}
