//! The named entries that the files of the user hold, such as the users of `users.users`.

mod gone;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_edit::{
    EditError, comments, count_in_entry, dotted, name_in, remove_entry, set_in_entry,
};
use drakeflake_flake::{Nix, Target};
use drakeflake_render::{NixValue, OptionName, render_value, split_option_name};
use drakeflake_validate::{OptionType, parse_input};
pub use gone::verify_gone;
use serde::Deserialize;

use super::super::Hub;
use super::super::checkup::{CheckupMsg, FileChange};
use super::error::OwnFileError;
use super::hosts::Imports;
use super::moving::load;
use super::place::{inside, place};
use super::placing::check_unmanaged;
use super::plan::{checked, file_change, target_of};
use super::verdict::{Check, Expected};
use super::{OwnFilesMsg, OwnOption, OwnPlan, flake_folder, shown_name};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EntryField {
    pub name: OptionName,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub input: String,
}

impl From<&EntryField> for OwnOption {
    fn from(field: &EntryField) -> Self {
        Self {
            name: field.name.clone(),
            type_name: field.type_name.clone(),
        }
    }
}

/// An entry with the files that hold it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OwnEntry {
    pub entry: OptionName,
    /// An option that no file sets yet goes into the first one.
    pub files: Vec<PathBuf>,
    #[serde(default)]
    pub fields: Vec<EntryField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryRequest {
    Set(OwnEntry),
    Remove(OwnEntry),
}

/// What can be done with an entry in the files of the user.
#[derive(Debug)]
pub struct EntryPlace {
    pub entry: OptionName,
    /// The file with most of the options comes first.
    pub files: Vec<EntryFile>,
    /// Only options that a file sets.
    pub fields: Vec<(OptionName, FieldPlace)>,
    pub removal: Result<(), OwnFileError>,
}

#[derive(Debug)]
pub struct EntryFile {
    pub path: PathBuf,
    pub name: String,
    pub refusal: Option<OwnFileError>,
}

#[derive(Debug)]
pub struct FieldPlace {
    pub file: String,
    /// The value as the editor of the option shows it.
    pub input: Result<String, OwnFileError>,
}

struct OwnText {
    path: PathBuf,
    name: String,
    /// Also of a file that may not be written, since it can set an option too.
    text: String,
    refusal: Option<OwnFileError>,
}

impl OwnText {
    fn read(dir: &Path, path: &Path, entry: &OptionName) -> Self {
        let text = std::fs::read_to_string(dir.join(path)).unwrap_or_default();

        let refusal = inside(dir, path)
            .and_then(|file| file.read_own())
            .and_then(|own| {
                name_in(&own, entry)
                    .map(|_| ())
                    .ok_or_else(|| EditError::NotFound.into())
            })
            .err();

        Self {
            path: path.to_path_buf(),
            name: shown_name(dir, path),
            text,
            refusal,
        }
    }
}

fn read_all(dir: &Path, own: &OwnEntry) -> Vec<OwnText> {
    let mut texts: Vec<OwnText> = Vec::new();

    for path in &own.files {
        if !texts.iter().any(|known| known.path == *path) {
            texts.push(OwnText::read(dir, path, &own.entry));
        }
    }

    texts
}

/// The file that sets `option`, if there is one.
fn holder<'a>(
    texts: &'a [OwnText],
    option: &OptionName,
) -> Result<Option<&'a OwnText>, OwnFileError> {
    let holding: Vec<&OwnText> = texts
        .iter()
        .filter(|own| name_in(&own.text, option).is_some())
        .collect();

    match holding.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(only)),
        several => Err(OwnFileError::several(
            several.iter().map(|own| own.name.clone()),
        )),
    }
}

pub fn look(hub: &Arc<Hub>, key: String, entries: Vec<OwnEntry>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("own-entries", move |hub, _| {
        let Ok(dir) = flake_folder(hub) else {
            return;
        };

        let places = entries.iter().map(|own| place_of(&dir, own)).collect();

        hub.post_about_target(epoch, |mail| {
            mail.checkup
                .post(CheckupMsg::Own(OwnFilesMsg::Entries { key, places }));
        });
    });
}

pub fn place_of(dir: &Path, own: &OwnEntry) -> EntryPlace {
    let mut texts = read_all(dir, own);
    texts.sort_by_key(|file| {
        let name = name_in(&file.text, &own.entry);
        core::cmp::Reverse(name.map_or(0, |name| count_in_entry(&file.text, &name)))
    });

    let field = |field: &EntryField| {
        let place = match holder(&texts, &field.name) {
            Ok(None) => return None,
            Ok(Some(file)) => FieldPlace {
                file: file.name.clone(),
                input: place(dir, &field.into(), file.path.clone()).input,
            },
            Err(error) => FieldPlace {
                file: String::new(),
                input: Err(error),
            },
        };

        Some((field.name.clone(), place))
    };

    EntryPlace {
        entry: own.entry.clone(),
        fields: own.fields.iter().filter_map(field).collect(),
        removal: removed(dir, own).map(|_| ()),
        files: texts
            .into_iter()
            .map(|file| EntryFile {
                path: file.path,
                name: file.name,
                refusal: file.refusal,
            })
            .collect(),
    }
}

pub fn plan(hub: &Hub, nix: &Nix, request: &EntryRequest) -> Result<OwnPlan, OwnFileError> {
    match request {
        EntryRequest::Set(own) => plan_values(hub, nix, own),
        EntryRequest::Remove(own) => plan_removal(hub, nix, own),
    }
}

fn plan_values(hub: &Hub, nix: &Nix, own: &OwnEntry) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let values = own
        .fields
        .iter()
        .map(value_of)
        .collect::<Result<Vec<_>, _>>()?;

    let session = hub.session();
    let managed = load(session, &session.managed_file()?)?;

    for (option, _) in &values {
        check_unmanaged(session, &managed, &option.name)
            .map_err(|error| OwnFileError::at(&option.name, error))?;
    }

    let changes = edited(nix, &flake_folder(hub)?, own, &values)?;
    let mut notes = Vec::new();
    let mut checks = Vec::new();

    for (option, value) in values {
        let (expected, note) = checked(nix, &target, &option, &value)
            .map_err(|error| OwnFileError::at(&option.name, error))?;

        notes.extend(note.map(|note| format!("{}: {note}", option.name)));
        checks.push(Check {
            option: option.name,
            expected,
        });
    }

    let mut touched: Vec<OptionName> = checks.iter().map(|check| check.option.clone()).collect();
    touched.push(split(&own.entry).0);

    Ok(OwnPlan {
        hosts: hosts_of(hub, nix, &target, &changes)?,
        own: changes,
        handover: None,
        notes,
        checks,
        touched,
    })
}

fn value_of(field: &EntryField) -> Result<(OwnOption, NixValue), OwnFileError> {
    let ty = OptionType::from(field.type_name.as_str());

    parse_input(&ty, &field.input)
        .map(|value| (field.into(), value))
        .map_err(|error| OwnFileError::at(&field.name, OwnFileError::other(error)))
}

fn edited(
    nix: &Nix,
    dir: &Path,
    own: &OwnEntry,
    values: &[(OwnOption, NixValue)],
) -> Result<Vec<FileChange>, OwnFileError> {
    let texts = read_all(dir, own);
    let mut by_file: BTreeMap<&Path, Vec<(OptionName, String)>> = BTreeMap::new();

    for (option, value) in values {
        let file = holder(&texts, &option.name)
            .map_err(|error| OwnFileError::at(&option.name, error))?
            .or_else(|| texts.first())
            .ok_or(EditError::NotFound)?;

        let name = name_below(&file.text, &own.entry, &option.name).ok_or(EditError::NotFound)?;
        let edits = by_file.entry(&file.path).or_default();
        edits.push((name, render_value(value)));
    }

    let mut changes = Vec::new();

    for (path, edits) in by_file {
        let file = inside(dir, path)?;
        let before = file.read_own()?;
        let name = name_in(&before, &own.entry).ok_or(EditError::NotFound)?;

        let after = set_in_entry(&before, &name, &edits).map_err(|(option, error)| {
            OwnFileError::at(&file.name, OwnFileError::at(&option, error.into()))
        })?;

        if before != after {
            changes.push(file_change(nix.context(), file.name, before, after)?);
        }
    }

    if changes.is_empty() {
        Err(OwnFileError::SameValue)
    } else {
        Ok(changes)
    }
}

fn plan_removal(hub: &Hub, nix: &Nix, own: &OwnEntry) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let texts = removed(&flake_folder(hub)?, own)?;

    let loses_comments = texts
        .iter()
        .any(|(_, before, after)| comments(before) != comments(after));

    let changes = texts
        .into_iter()
        .map(|(file, before, after)| file_change(nix.context(), file, before, after))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(OwnPlan {
        hosts: hosts_of(hub, nix, &target, &changes)?,
        own: changes,
        handover: None,
        notes: loses_comments
            .then(|| "The comments inside of the entry are removed with it.".to_owned())
            .into_iter()
            .collect(),
        checks: vec![Check {
            option: own.entry.clone(),
            expected: Expected::Gone,
        }],
        touched: vec![split(&own.entry).0],
    })
}

/// The name and the text of every file, before and after. One file that has to stay keeps all of them.
fn removed(dir: &Path, own: &OwnEntry) -> Result<Vec<(String, String, String)>, OwnFileError> {
    let texts = read_all(dir, own);

    if texts.is_empty() {
        return Err(EditError::NotFound.into());
    }

    texts
        .into_iter()
        .map(|own_text| {
            let file = inside(dir, &own_text.path)?;
            let before = file.read_own()?;

            let after = name_in(&before, &own.entry)
                .ok_or(EditError::NotFound)
                .and_then(|entry| remove_entry(&before, &entry))
                .map_err(|error| OwnFileError::at(&own_text.name, error.into()))?;

            Ok((file.name, before, after))
        })
        .collect()
}

fn hosts_of(
    hub: &Hub,
    nix: &Nix,
    target: &Target,
    changes: &[FileChange],
) -> Result<Vec<super::Hosts>, OwnFileError> {
    let imports = Imports::read(hub, nix, target, &flake_folder(hub)?)?;
    Ok(changes
        .iter()
        .map(|change| imports.of(&change.file))
        .collect())
}

/// `option` as the file names it, which can set the entry but not the option yet.
fn name_below(text: &str, entry: &OptionName, option: &OptionName) -> Option<OptionName> {
    let below = option.as_str().strip_prefix(entry.as_str())?;
    Some(format!("{}{below}", name_in(text, entry)?).into())
}

/// The option that holds the entry, and the name of the entry in it.
fn split(entry: &OptionName) -> (OptionName, String) {
    let mut parts = split_option_name(entry.as_str());
    let label = parts.pop().unwrap_or_default();
    (dotted(&parts).into(), label)
}
