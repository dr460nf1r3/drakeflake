//! A setting of the user that goes into the generated file.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_edit::{
    Definition, EditError, Wrapper, comments, definition, name_in, remove, uses,
};
use drakeflake_file::{ManagedOptionExt as _, OVERRIDE_PRIORITY};
use drakeflake_flake::Nix;
use drakeflake_plan::{InputMode, ManagedOption, Priority};
use drakeflake_validate::{OptionType, ValueShape, parse_input, value_to_input};

use super::super::checkup::CheckupMsg;
use super::super::setup::relative_to;
use super::super::{Hub, import};
use super::error::{OwnFileError, refusal};
use super::hosts::Imports;
use super::moving::{generated_changes, load, own_text, with_paths_for};
use super::place::{inside, json, sets_by_full_name};
use super::placing::check_unmanaged;
use super::plan::{Edited, check_type, file_change, target_of};
use super::verdict::unchanged;
use super::{Handover, OwnFilesMsg, OwnOption, OwnPlan, flake_folder, shown_name};

/// The one file of the user that sets an option, and why DrakeFlake cannot take over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adoption {
    pub option: OwnOption,
    pub file: PathBuf,
    /// Empty when the setting can leave the file.
    pub refusal: String,
}

struct Taken {
    /// Relative to the flake folder.
    file: String,
    text: Edited,
    option: ManagedOption,
}

pub fn look(hub: &Arc<Hub>, option: OwnOption, files: Vec<PathBuf>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("own-adoption", move |hub, _| {
        let Ok(dir) = flake_folder(hub) else {
            return;
        };

        let name = option.name.clone();
        let adoption = adoption(&dir, option, files);

        hub.post_about_target(epoch, |mail| {
            mail.checkup.post(CheckupMsg::Own(OwnFilesMsg::Adoptable {
                option: name,
                adoption,
            }));
        });
    });
}

pub fn adoption(dir: &Path, option: OwnOption, files: Vec<PathBuf>) -> Option<Adoption> {
    let mut own: Vec<PathBuf> = files
        .into_iter()
        .filter(|file| own_text(dir, &file.to_string_lossy()).is_some())
        .collect();

    own.sort();
    own.dedup();

    let result = if own.len() > 1 {
        Err(OwnFileError::several(
            own.iter().map(|file| shown_name(dir, file)),
        ))
    } else {
        take(dir, &option, own.first()?).map(|_| ())
    };

    Some(Adoption {
        option,
        file: own.into_iter().next()?,
        refusal: refusal(result),
    })
}

fn take(dir: &Path, option: &OwnOption, file: &Path) -> Result<Taken, OwnFileError> {
    let file = inside(dir, file)?;
    let before = file.read_own()?;
    let name = name_in(&before, &option.name).ok_or(EditError::NotFound)?;
    let found = definition(&before, &name)?;

    if name != option.name && uses(&found.expression, "config") {
        return Err(EditError::OtherConfig.into());
    }

    let after = remove(&before, &name)?;
    let managed = managed_option(&option.type_name, found)?;

    managed
        .check_settings(option.name.as_str())
        .map_err(OwnFileError::other)?;

    Ok(Taken {
        file: file.name,
        text: Edited { before, after },
        option: managed.normalized(),
    })
}

fn managed_option(type_name: &str, found: Definition) -> Result<ManagedOption, OwnFileError> {
    let ty = OptionType::from(type_name);

    let typed = found.value.and_then(|value| {
        let input = value_to_input(&ty, &json(&value)?)?;
        (parse_input(&ty, &input).ok()? == value).then_some(input)
    });

    let (mode, input) = typed.map_or((InputMode::Expression, found.expression), |input| {
        (InputMode::Typed, input)
    });

    let mut option = ManagedOption {
        mode,
        ..ManagedOption::typed(type_name, input)
    };

    option.priority = match found.wrapper {
        Wrapper::None => None,
        Wrapper::Default => Some(Priority::Default),
        Wrapper::Force if option.shape() == ValueShape::Scalar => Some(Priority::Force),
        Wrapper::Force => Some(Priority::Replace),
        Wrapper::Before => Some(Priority::Before),
        Wrapper::After => Some(Priority::After),
        Wrapper::Override(number) if number == i64::from(OVERRIDE_PRIORITY) => {
            Some(Priority::Override)
        }
        Wrapper::Override(_) => return Err(EditError::Priority.into()),
    };

    Ok(option)
}

pub fn plan(
    hub: &Hub,
    nix: &Nix,
    option: &OwnOption,
    file: &Path,
) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let session = hub.session();
    let entry = session.managed_file()?;
    let managed = load(session, &entry)?;
    check_unmanaged(session, &managed, &option.name)?;

    let taken = take(&dir, option, file)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;
    let generated = generated_name(hub, &dir, &entry, &imports)?;
    check_only_one(&dir, option, &taken.file, &imports)?;

    let adopted = with_paths_for(&taken.option, &dir, (Path::new(&taken.file), &entry))?;

    let mut notes: Vec<String> = check_type(
        nix,
        &target,
        &option.name,
        &adopted.check_source().map_err(OwnFileError::other)?,
    )?
    .into_iter()
    .chain(hosts_notes(&imports, &taken.file, &generated))
    .collect();

    if comments(&taken.text.before) != comments(&taken.text.after) {
        notes.push("The comment next to the setting is removed with it.".to_owned());
    }

    let mut after = managed.clone();
    after
        .options
        .insert(option.name.clone(), adopted.into_owned());

    let Edited {
        before,
        after: left,
    } = taken.text;

    Ok(OwnPlan {
        hosts: vec![imports.of(&taken.file)],
        own: vec![file_change(nix.context(), taken.file, before, left)?],
        handover: Some(Handover {
            generated: generated_changes(session, nix, &dir, &after)?,
            before: managed,
            after,
        }),
        notes,
        checks: unchanged(nix, &target, vec![option.name.clone()]),
        touched: vec![option.name.clone()],
    })
}

fn generated_name(
    hub: &Hub,
    dir: &Path,
    entry: &Path,
    imports: &Imports,
) -> Result<String, OwnFileError> {
    let name = dir
        .canonicalize()
        .ok()
        .and_then(|dir| relative_to(entry, &dir))
        .map_or_else(|| shown_name(dir, entry), |name| name.display().to_string());

    if import::known(hub.session(), dir, entry) || imports.own_files().contains(&name) {
        Ok(name)
    } else {
        Err(OwnFileError::NotImportedYet(name))
    }
}

fn check_only_one(
    dir: &Path,
    option: &OwnOption,
    file: &str,
    imports: &Imports,
) -> Result<(), OwnFileError> {
    let others: Vec<String> = imports
        .own_files()
        .into_iter()
        .filter(|other| other != file)
        .filter(|other| {
            own_text(dir, other)
                .and_then(Result::ok)
                .is_some_and(|text| sets_by_full_name(&text, &option.name))
        })
        .collect();

    if others.is_empty() {
        Ok(())
    } else {
        Err(OwnFileError::several(
            core::iter::once(file.to_owned()).chain(others),
        ))
    }
}

/// Tells about hosts that import only one of the two files.
fn hosts_notes(imports: &Imports, own: &str, generated: &str) -> Vec<String> {
    let (from, to) = (imports.of(own), imports.of(generated));

    let only = |names: &[String], others: &[String]| {
        let left: Vec<&str> = names
            .iter()
            .filter(|name| !others.contains(name))
            .map(String::as_str)
            .collect();

        (!left.is_empty()).then(|| left.join(", "))
    };

    let without = only(&from.names, &to.names).map(|hosts| {
        format!("These hosts do not import {generated}, so they lose the setting: {hosts}")
    });

    let with = only(&to.names, &from.names)
        .map(|hosts| format!("These hosts import {generated}, so they get the setting: {hosts}"));

    let unknown = (from.incomplete || to.incomplete).then(|| {
        format!(
            "Other hosts or users can import {own} too. They lose the setting unless {generated} sets it for them."
        )
    });

    without.into_iter().chain(with).chain(unknown).collect()
}
