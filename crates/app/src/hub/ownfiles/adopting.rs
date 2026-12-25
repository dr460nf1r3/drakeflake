//! A setting of the user that goes into the generated file.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_edit::{Definition, EditError, Wrapper, comments};
use drakeflake_file::{ManagedOptionExt as _, OVERRIDE_PRIORITY};
use drakeflake_flake::Nix;
use drakeflake_state::{InputMode, ManagedOption, Priority};
use drakeflake_validate::{OptionType, ValueShape, parse_input, value_to_input};

use super::super::changeset::{flake_folder, json, load, shown_name};
use super::super::session::Session;
use super::super::setup::relative_to;
use super::super::{Hub, import};
use super::error::{OwnFileError, refusal};
use super::files::Files;
use super::moving::with_paths_for;
use super::placing::check_unmanaged;
use super::planning::{Edited, Planning};
use super::{OwnFilesMsg, OwnOption, OwnPlan};

/// The one file of the user that sets an option, and why DrakeFlake cannot take over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adoption {
    pub option: OwnOption,
    pub file: PathBuf,
    /// Empty when the setting can leave the file.
    pub refusal: String,
}

struct Taken {
    left: Edited,
    option: ManagedOption,
}

pub fn look(hub: &Arc<Hub>, option: OwnOption, files: Vec<PathBuf>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("own-adoption", move |hub, _| {
        let Ok(dir) = flake_folder(hub) else {
            return;
        };

        let name = option.name.clone();
        let adoption = adoption(&Files::look(dir), option, files);

        hub.post_about_target(epoch, |mail| {
            mail.own_files.post(OwnFilesMsg::Adoptable {
                option: name,
                adoption,
            });
        });
    });
}

pub fn adoption(files: &Files, option: OwnOption, set_in: Vec<PathBuf>) -> Option<Adoption> {
    let mut own: Vec<PathBuf> = set_in
        .into_iter()
        .filter(|file| !files.named(file).is_generated)
        .collect();

    own.sort();
    own.dedup();

    let result = if own.len() > 1 {
        Err(OwnFileError::several(
            own.iter().map(|file| shown_name(files.dir(), file)),
        ))
    } else {
        take(files, &option, own.first()?).map(|_| ())
    };

    Some(Adoption {
        option,
        file: own.into_iter().next()?,
        refusal: refusal(result),
    })
}

fn take(files: &Files, option: &OwnOption, file: &Path) -> Result<Taken, OwnFileError> {
    let file = files.open(file)?;
    let found = file.module().definition(&option.name)?;
    let after = file.module().remove(&option.name)?;
    let managed = managed_option(&option.type_name, found)?;

    managed
        .check_settings(option.name.as_str())
        .map_err(OwnFileError::other)?;

    Ok(Taken {
        left: Edited { file, after },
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
    let session = hub.session();
    let entry = session.managed_file()?;
    let managed = load(session, &entry)?;
    check_unmanaged(session, &managed, &option.name)?;

    let planning = Planning::start(hub, nix)?;
    let files = &planning.files;
    let Taken {
        left,
        option: taken,
    } = take(files, option, file)?;

    let generated = generated_name(session, files, &entry)?;
    check_only_one(files, option, &left.file.name)?;

    let adopted = with_paths_for(&taken, files.dir(), (Path::new(&left.file.name), &entry))?;
    let source = adopted.check_source().map_err(OwnFileError::other)?;

    let mut notes: Vec<String> = planning
        .check_type(&option.name, &source)?
        .into_iter()
        .chain(hosts_notes(files, &left.file.name, &generated))
        .collect();

    if comments(&left.file.text) != comments(&left.after) {
        notes.push("The comment next to the setting is removed with it.".to_owned());
    }

    let mut after = managed.clone();
    after
        .options
        .insert(option.name.clone(), adopted.into_owned());

    planning.move_setting(&option.name, left, (managed, after), notes)
}

fn generated_name(session: &Session, files: &Files, entry: &Path) -> Result<String, OwnFileError> {
    let dir = files.dir();

    let name = dir
        .canonicalize()
        .ok()
        .and_then(|dir| relative_to(entry, &dir))
        .map_or_else(|| shown_name(dir, entry), |name| name.display().to_string());

    if import::known(session, dir, entry) || files.is_imported(&name) {
        Ok(name)
    } else {
        Err(OwnFileError::NotImportedYet(name))
    }
}

fn check_only_one(files: &Files, option: &OwnOption, file: &str) -> Result<(), OwnFileError> {
    let others: Vec<String> = files
        .takers()
        .filter(|other| other.file.name != file && other.may_set(&option.name))
        .map(|other| other.file.name.clone())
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
fn hosts_notes(files: &Files, own: &str, generated: &str) -> Vec<String> {
    let (from, to) = (files.hosts_of(own), files.hosts_of(generated));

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
