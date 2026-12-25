use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_edit::Module;
use drakeflake_flake::Nix;
use drakeflake_render::{OptionName, render_value};
use drakeflake_validate::{OptionType, parse_input};

use super::super::Hub;
use super::super::changeset::{Affects, ChangeSet, FileError, shown_name};
use super::error::OwnFileError;
use super::files::Files;
use super::planning::{Edited, Planning};
use super::{OwnOption, OwnPlan, Renaming};

pub fn change(
    hub: &Hub,
    nix: &Nix,
    option: &OwnOption,
    file: &Path,
    input: &str,
) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let file = planning.files.open_with(file, &option.name)?;

    let ty = OptionType::from(option.type_name.as_str());
    let value = parse_input(&ty, input).map_err(OwnFileError::other)?;
    let after = file.module().replace(&option.name, &render_value(&value))?;

    if after == file.text {
        return Err(FileError::SameValue.into());
    }

    let (expected, note) = planning.checked(option, &value)?;

    planning.one_setting(
        &option.name,
        Edited { file, after },
        (expected, note.into_iter().collect()),
    )
}

/// What cannot be renamed is left out and named.
pub fn rename(hub: &Hub, nix: &Nix, renamings: &[Renaming]) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let mut files: BTreeMap<String, Edited> = BTreeMap::new();
    let mut renamed: Vec<&Renaming> = Vec::new();
    let mut notes = Vec::new();

    for renaming in renamings {
        match rename_one(&planning.files, &mut files, renaming) {
            Ok(()) => renamed.push(renaming),
            Err(error) => notes.push(format!(
                "{} in {} stays: {error}",
                renaming.from,
                shown_name(planning.dir(), &renaming.file)
            )),
        }
    }

    if renamed.is_empty() {
        return Err(OwnFileError::Nothing(notes.join("\n")));
    }

    let own = files
        .into_values()
        .filter(|edited| edited.file.text != edited.after)
        .map(|edited| planning.change(edited))
        .collect::<Result<Vec<_>, _>>()?;

    let mut wanted: Vec<OptionName> = renamed.iter().map(|each| each.to.clone()).collect();
    wanted.sort();
    wanted.dedup();

    let affected = renamed
        .into_iter()
        .flat_map(|each| [each.from.clone(), each.to.clone()])
        .collect();

    let changes =
        ChangeSet::new(own, Affects::Options(affected)).checked(planning.unchanged(wanted));

    Ok(planning.plan(changes, notes))
}

fn rename_one(
    files: &Files,
    edited: &mut BTreeMap<String, Edited>,
    renaming: &Renaming,
) -> Result<(), OwnFileError> {
    let file = files.open(&renaming.file)?;

    let edited = edited.entry(file.name.clone()).or_insert_with(|| Edited {
        after: file.text.clone(),
        file,
    });

    edited.after =
        Module::new(&edited.after, edited.file.imported_by).rename(&renaming.from, &renaming.to)?;

    Ok(())
}
