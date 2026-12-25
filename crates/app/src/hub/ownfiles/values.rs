use std::collections::BTreeSet;
use std::path::Path;

use drakeflake_edit::stands_alone;
use drakeflake_flake::{Definitions, FlakeError, Nix, definitions};
use drakeflake_plan::has_generated_header;
use drakeflake_render::OptionName;

use super::super::Hub;
use super::error::OwnFileError;
use super::hosts::Imports;
use super::place::{Own, sets_by_full_name};
use super::plan::{check_type, file_change, one_setting, target_of};
use super::verdict::Expected;
use super::{OwnPlan, flake_folder};

const LATER: &str = "The value can depend on the file around it, so it is checked after the write.";

pub fn remove(
    hub: &Hub,
    nix: &Nix,
    option: &OptionName,
    file: &Path,
) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let setting = Own::read(&dir, option, file)?;
    let after = setting.without()?;
    let own = file_change(nix.context(), setting.file.name, setting.text, after)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;

    let found = match definitions(nix, &target, option) {
        Err(error) if error.is_cancelled() => return Err(error.into()),
        found => found,
    };

    let winning = match &found {
        Ok(Some(found)) => found.files.as_slice(),
        Ok(None) | Err(_) => &[],
    };

    let places = also_set(&dir, option, (&imports, &own.file), winning);
    let note = what_is_left(&places, &found);

    Ok(one_setting(
        option,
        own,
        &imports,
        (Expected::AnyValue, vec![note]),
    ))
}

pub fn rewrite(
    hub: &Hub,
    nix: &Nix,
    option: &OptionName,
    file: &Path,
    text: &str,
) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let setting = Own::read(&dir, option, file)?;
    let after = drakeflake_edit::rewrite(&setting.text, &setting.name, text)?;

    // The names of a Home Manager module are not the ones of the system.
    let alone = setting.name == *option && stands_alone(&setting.text, &setting.name, text);
    let own = file_change(nix.context(), setting.file.name, setting.text, after)?;

    let checked = alone
        && check_type(nix, &target, option, text)?
            .inspect(|note| log::info!("{option} is checked after the write: {note}"))
            .is_none();

    let notes = if checked {
        Vec::new()
    } else {
        vec![LATER.to_owned()]
    };

    Ok(one_setting(
        option,
        own,
        &Imports::read(hub, nix, &target, &dir)?,
        (Expected::AnyValue, notes),
    ))
}

/// The places that set `option` too, for the user.
fn also_set(
    dir: &Path,
    option: &OptionName,
    (imports, changed): (&Imports, &str),
    winning: &[String],
) -> Vec<String> {
    // The evaluation leaves out what a stronger definition hides.
    let mut own: BTreeSet<String> = imports
        .own_files()
        .into_iter()
        .filter(|name| {
            std::fs::read_to_string(dir.join(name))
                .is_ok_and(|text| sets_by_full_name(&text, option))
        })
        .collect();

    let mut foreign = BTreeSet::new();

    for file in winning {
        // A module of a flake adds how it was imported.
        let file = file
            .split_once(", via ")
            .map_or(file.as_str(), |(file, _)| file);

        if let Some(name) = imports.name_of(file) {
            own.insert(name);
        } else {
            foreign.insert(file);
        }
    }

    own.remove(changed);
    let mut places: Vec<String> = own.iter().map(|name| shown(dir, name)).collect();

    match foreign.len() {
        0 => {}
        1 => places.push("1 other module".to_owned()),
        count => places.push(format!("{count} other modules")),
    }

    places
}

fn what_is_left(places: &[String], found: &Result<Option<Definitions>, FlakeError>) -> String {
    if !places.is_empty() {
        return format!("This option is also set in: {}.", places.join(", "));
    }

    match found {
        Ok(Some(Definitions {
            has_default: true,
            files: _,
        })) => {
            "No other file was found that sets this option. It goes back to its default, or to a weaker value that a module gives it."
        }
        Ok(Some(Definitions {
            has_default: false,
            files: _,
        })) => {
            "No other file was found that sets this option, and it has no default. It may have no value afterwards."
        }
        Ok(None) => "No other file was found that sets this option.",
        Err(error) => return format!("What else sets this option was not checked: {error}"),
    }
    .to_owned()
}

fn shown(dir: &Path, name: &str) -> String {
    let generated =
        std::fs::read_to_string(dir.join(name)).is_ok_and(|text| has_generated_header(&text));

    if generated {
        format!("{name} (written by DrakeFlake)")
    } else {
        name.to_owned()
    }
}
