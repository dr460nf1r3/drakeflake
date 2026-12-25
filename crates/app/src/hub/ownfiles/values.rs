use std::collections::BTreeSet;
use std::path::Path;

use drakeflake_flake::{Definitions, FlakeError, Nix, definitions};
use drakeflake_render::OptionName;

use super::super::Hub;
use super::super::changeset::Expected;
use super::OwnPlan;
use super::error::OwnFileError;
use super::files::Files;
use super::place::without;
use super::planning::{Edited, Planning};

const LATER: &str = "The value can depend on the file around it, so it is checked after the write.";

pub fn remove(
    hub: &Hub,
    nix: &Nix,
    option: &OptionName,
    file: &Path,
) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let file = planning.files.open_with(file, option)?;
    let after = without(&file, option)?;

    let found = match definitions(nix, &planning.target, option) {
        Err(error) if error.is_cancelled() => return Err(error.into()),
        found => found,
    };

    let winning = match &found {
        Ok(Some(found)) => found.files.as_slice(),
        Ok(None) | Err(_) => &[],
    };

    let places = also_set(&planning.files, option, &file.name, winning);
    let note = what_is_left(&places, &found);

    planning.one_setting(
        option,
        Edited { file, after },
        (Expected::AnyValue, vec![note]),
    )
}

pub fn rewrite(
    hub: &Hub,
    nix: &Nix,
    option: &OptionName,
    file: &Path,
    text: &str,
) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let file = planning.files.open_with(file, option)?;
    let after = file.module().rewrite(option, text)?;

    let checked = file.module().stands_alone(option, text)
        && planning
            .check_type(option, text)?
            .inspect(|note| log::info!("{option} is checked after the write: {note}"))
            .is_none();

    let notes = if checked {
        Vec::new()
    } else {
        vec![LATER.to_owned()]
    };

    planning.one_setting(option, Edited { file, after }, (Expected::AnyValue, notes))
}

/// The places that set `option` too, for the user.
fn also_set(files: &Files, option: &OptionName, changed: &str, winning: &[String]) -> Vec<String> {
    // The evaluation leaves out what a stronger definition hides.
    let mut own: BTreeSet<String> = files
        .imported()
        .iter()
        .filter(|each| each.may_set(option))
        .map(|each| each.file.name.clone())
        .collect();

    let mut foreign = BTreeSet::new();

    for file in winning {
        // A module of a flake adds how it was imported.
        let file = file
            .split_once(", via ")
            .map_or(file.as_str(), |(file, _)| file);

        if let Some(name) = files.name_of(file) {
            own.insert(name);
        } else {
            foreign.insert(file);
        }
    }

    own.remove(changed);
    let mut places: Vec<String> = own.iter().map(|name| shown(files, name)).collect();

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

fn shown(files: &Files, name: &str) -> String {
    let is_generated = files
        .imported()
        .iter()
        .any(|each| each.is_generated && each.file.name == name);

    if is_generated {
        format!("{name} (written by DrakeFlake)")
    } else {
        name.to_owned()
    }
}
