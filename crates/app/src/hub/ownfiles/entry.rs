//! The named entries that the files of the user hold, such as the users of `users.users`.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_edit::{EditError, comments};
use drakeflake_file::ManagedOptionExt as _;
use drakeflake_flake::Nix;
use drakeflake_render::{NixValue, OptionName, render_value};
use drakeflake_state::ManagedOption;
use drakeflake_validate::{OptionType, ValueShape, parse_input, value_shape};
use serde::Deserialize;

use super::super::Hub;
use super::super::changeset::{
    Affects, ChangeSet, Check, Expected, FileChange, FileError, flake_folder, split,
};
use super::error::OwnFileError;
use super::files::{Files, Imported};
use super::place::{input_in, joined_in};
use super::placing::check_unmanaged;
use super::planning::{Edited, Planning};
use super::{OwnFilesMsg, OwnOption, OwnPlan};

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
    pub refusal: Option<String>,
}

#[derive(Debug)]
pub struct FieldPlace {
    pub file: String,
    /// The value as the editor of the option shows it.
    pub input: Result<String, OwnFileError>,
}

/// A file as the page names it.
struct Holding {
    path: PathBuf,
    own: Imported,
}

/// The new values for the options of one file.
type Edits<'a> = (&'a Imported, Vec<(OptionName, String)>);

fn read_all(files: &Files, own: &OwnEntry) -> Vec<Holding> {
    let mut read: Vec<Holding> = Vec::new();

    for path in &own.files {
        if !read.iter().any(|known| known.path == *path) {
            read.push(Holding {
                path: path.clone(),
                own: files.named(path),
            });
        }
    }

    read
}

/// The file that sets `option`, if there is one.
fn holder<'a>(
    files: &'a [Holding],
    option: &OptionName,
) -> Result<Option<&'a Imported>, OwnFileError> {
    let holding: Vec<&Imported> = files
        .iter()
        .map(|each| &each.own)
        .filter(|own| own.may_set(option))
        .collect();

    match holding.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(only)),
        several => Err(OwnFileError::several(
            several.iter().map(|own| own.file.name.clone()),
        )),
    }
}

pub fn look(hub: &Arc<Hub>, key: String, entries: Vec<OwnEntry>) {
    hub.tell_about_target("own-entries", move |job, _| {
        let Ok(dir) = flake_folder(&job.hub) else {
            return;
        };

        let files = Files::look(dir);
        let places = entries.iter().map(|own| place_of(&files, own)).collect();

        job.post(|mail| {
            mail.own_files.post(OwnFilesMsg::Entries { key, places });
        });
    });
}

pub fn place_of(files: &Files, own: &OwnEntry) -> EntryPlace {
    let mut holding = read_all(files, own);

    holding
        .sort_by_key(|each| core::cmp::Reverse(each.own.file.module().count_in_entry(&own.entry)));

    let field = |field: &EntryField| {
        let place = match holder(&holding, &field.name) {
            Ok(None) => return None,
            Ok(Some(held)) => FieldPlace {
                file: held.file.name.clone(),
                input: held
                    .own()
                    .and_then(|file| input_in(file.module(), &field.name, &field.type_name)),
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
        removal: removed(files, own).map(|_| ()),
        files: holding
            .into_iter()
            .map(|Holding { path, own: held }| EntryFile {
                path,
                refusal: held
                    .own()
                    .and_then(|file| Ok(file.module().check_sets(&own.entry)?))
                    .err()
                    .map(|error| error.to_string()),
                name: held.file.name,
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
    let values = own
        .fields
        .iter()
        .map(value_of)
        .collect::<Result<Vec<_>, _>>()?;

    let planning = Planning::start(hub, nix)?;
    let managed = planning.managed()?;

    for (option, _) in &values {
        check_unmanaged(planning.session(), &managed, &option.name)
            .map_err(|error| OwnFileError::at(&option.name, error))?;
    }

    let changes = edited(&planning, own)?;
    let mut notes = Vec::new();
    let mut checks = Vec::new();

    for (option, value) in values {
        let (expected, note) = planning
            .checked(&option, &value)
            .map_err(|error| OwnFileError::at(&option.name, error))?;

        notes.extend(note.map(|note| format!("{}: {note}", option.name)));
        checks.push(Check {
            // A set that is added to has the names of the other definitions too.
            expected: if value_shape(&option.type_name) == ValueShape::Attrs {
                Expected::AnyValue
            } else {
                expected
            },
            option: option.name,
        });
    }

    let mut affected: Vec<OptionName> = checks.iter().map(|check| check.option.clone()).collect();
    affected.push(split(&own.entry).0);

    let changes = ChangeSet::new(changes, Affects::Options(affected)).checked(checks);
    Ok(planning.plan(changes, notes))
}

fn value_of(field: &EntryField) -> Result<(OwnOption, NixValue), OwnFileError> {
    let ty = OptionType::from(field.type_name.as_str());

    parse_input(&ty, &field.input)
        .map(|value| (field.into(), value))
        .map_err(|error| OwnFileError::at(&field.name, OwnFileError::other(error)))
}

/// The field with what the file already holds, when the typed value only adds to it.
fn beside<'a>(field: &'a EntryField, held: &Imported) -> Result<Cow<'a, EntryField>, OwnFileError> {
    let adds = ManagedOption::typed(field.type_name.as_str(), field.input.as_str()).adds();

    if !adds || !held.may_set(&field.name) {
        return Ok(Cow::Borrowed(field));
    }

    let module = held.file.module();

    joined_in(module, &field.name, (&field.type_name, &field.input))
        .map(|input| {
            Cow::Owned(EntryField {
                input,
                ..field.clone()
            })
        })
        .map_err(|error| OwnFileError::at(&field.name, error))
}

fn edited(planning: &Planning<'_>, own: &OwnEntry) -> Result<Vec<FileChange>, OwnFileError> {
    let holding = read_all(&planning.files, own);
    let mut by_file: BTreeMap<&str, Edits<'_>> = BTreeMap::new();

    for field in &own.fields {
        let option = OwnOption::from(field);
        let held = holder(&holding, &option.name)
            .map_err(|error| OwnFileError::at(&option.name, error))?
            .or_else(|| holding.first().map(|first| &first.own))
            .ok_or(EditError::NotFound)?;

        held.file.module().check_sets(&own.entry)?;
        let joined = beside(field, held)?;
        let (_, value) = value_of(&joined)?;

        by_file
            .entry(&held.file.name)
            .or_insert_with(|| (held, Vec::new()))
            .1
            .push((option.name.clone(), render_value(&value)));
    }

    let mut changes = Vec::new();

    for (held, edits) in by_file.into_values() {
        let file = held.own()?;

        let after = file
            .module()
            .set_in_entry(&own.entry, &edits)
            .map_err(|(option, error)| {
                OwnFileError::at(&file.name, OwnFileError::at(&option, error.into()))
            })?;

        if file.text != after {
            let file = file.clone();
            changes.push(planning.change(Edited { file, after })?);
        }
    }

    if changes.is_empty() {
        Err(FileError::SameValue.into())
    } else {
        Ok(changes)
    }
}

fn plan_removal(hub: &Hub, nix: &Nix, own: &OwnEntry) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let left = removed(&planning.files, own)?;

    let loses_comments = left
        .iter()
        .any(|edited| comments(&edited.file.text) != comments(&edited.after));

    let changes = left
        .into_iter()
        .map(|edited| planning.change(edited))
        .collect::<Result<Vec<_>, _>>()?;

    let checks = vec![Check {
        option: own.entry.clone(),
        expected: Expected::Gone,
    }];

    let affected = Affects::Options(vec![split(&own.entry).0]);

    Ok(planning.plan(
        ChangeSet::new(changes, affected).checked(checks),
        loses_comments
            .then(|| "The comments inside of the entry are removed with it.".to_owned())
            .into_iter()
            .collect(),
    ))
}

/// Every file without the entry. One file that has to stay keeps all of them.
fn removed(files: &Files, own: &OwnEntry) -> Result<Vec<Edited>, OwnFileError> {
    let holding = read_all(files, own);

    if holding.is_empty() {
        return Err(EditError::NotFound.into());
    }

    holding
        .into_iter()
        .map(|each| {
            let file = each.own.own()?;

            let after = file
                .module()
                .remove_entry(&own.entry)
                .map_err(|error| OwnFileError::at(&file.name, error.into()))?;

            Ok(Edited {
                file: file.clone(),
                after,
            })
        })
        .collect()
}
