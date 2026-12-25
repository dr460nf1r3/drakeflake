use std::path::Path;
use std::sync::Arc;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{EditError, add_package, name_in, remove_package};
use drakeflake_exec::CancelToken;
use drakeflake_file::{Owner, Place};
use drakeflake_flake::{Nix, PackageLists, SystemKind, Target, package_lists};
use drakeflake_plan::has_generated_header;
use drakeflake_render::{OptionName, PackageAttr, render_attr_name};
use drakeflake_validate::ERROR_KEY;
use serde::Serialize;
use serde_json::{Value, json};

use super::super::checkup::CheckupMsg;
use super::super::editor::local_copy;
use super::super::system::module_kind;
use super::super::{EvalError, Hub};
use super::error::{OwnFileError, refusal};
use super::hosts::Imports;
use super::place::inside;
use super::plan::{Edited, file_change, one_setting, target_of};
use super::verdict::Expected;
use super::{OwnFilesMsg, OwnPlan, flake_folder, shown_name};

const FONTS: &str = "fonts.packages";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListEdit {
    Add,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListQuery {
    pub attr: PackageAttr,
    pub edit: ListEdit,
    /// Empty for the whole system, or `home:<user>` or `user:<user>`.
    pub places: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListChange {
    pub query: ListQuery,
    pub option: OptionName,
    /// Relative to the flake folder.
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListPlace {
    /// Relative to the flake folder.
    pub file: String,
    pub option: OptionName,
    /// The file has no such list yet.
    pub fresh: bool,
    /// Empty when the file can be changed.
    pub refusal: String,
}

#[derive(Debug, Default)]
pub struct ListPlaces {
    pub places: Vec<ListPlace>,
    /// Lists that hold the package and cannot be changed.
    pub elsewhere: Vec<Holder>,
}

/// A file that puts the package into the list of `option`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Holder {
    pub option: OptionName,
    pub file: String,
    #[serde(skip)]
    pub own: bool,
}

pub fn look_for_lists(hub: &Arc<Hub>, query: ListQuery) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("package-lists", move |hub, nix| {
        let result = match query.edit {
            ListEdit::Add => takers(hub, nix, &query),
            ListEdit::Remove => holders(hub, nix, &query),
        }
        .inspect_err(|error| log::info!("no lists for {}: {error}", query.attr));

        hub.post_about_target(epoch, |mail| {
            mail.checkup
                .post(CheckupMsg::Own(OwnFilesMsg::Lists { query, result }));
        });
    })
}

/// The lists of one place. A new list is made for the first one.
fn options_of(kind: SystemKind, place: &str) -> Result<Vec<OptionName>, OwnFileError> {
    let place: Place = place.parse().map_err(OwnFileError::other)?;

    if place.specialisation.is_some() {
        return Err(OwnFileError::other(
            "The package lists of a specialisation are not changed.",
        ));
    }

    let of_user =
        |user: &str| OptionName::from(format!("users.users.{}.packages", render_attr_name(user)));

    Ok(match place.owner {
        Owner::System => {
            let packages = module_kind(kind).packages_path().into();

            match kind {
                SystemKind::NixOs | SystemKind::Darwin => vec![packages, FONTS.into()],
                SystemKind::Home => vec![packages],
            }
        }
        Owner::Home(user) => vec![
            format!(
                "home-manager.users.{}.home.packages",
                render_attr_name(user.as_str())
            )
            .into(),
            of_user(user.as_str()),
        ],
        Owner::User(user) => vec![of_user(user.as_str())],
    })
}

fn evaluated(nix: &Nix, target: &Target, query: &ListQuery) -> Result<PackageLists, OwnFileError> {
    let mut options = Vec::new();

    for place in &query.places {
        options.extend(options_of(target.kind, place)?);
    }

    let found = package_lists(nix, target, &query.attr, &options)?;

    if !found.known {
        return Err(OwnFileError::UnknownPackage(query.attr.clone()));
    }

    if !found.accepted {
        return Err(OwnFileError::RefusedPackage(query.attr.clone()));
    }

    Ok(found)
}

fn held(dir: &Path, found: &PackageLists) -> Vec<Holder> {
    let mut held: Vec<Holder> = Vec::new();

    for list in &found.lists {
        for definition in list.definitions.iter().filter(|each| each.holds) {
            let local = local_copy(&definition.file, dir);

            let holder = Holder {
                option: list.option.clone(),
                file: local.as_deref().map_or_else(
                    || module_name(&definition.file),
                    |path| shown_name(dir, path),
                ),
                own: local.is_some_and(|path| {
                    !std::fs::read_to_string(path).is_ok_and(|text| has_generated_header(&text))
                }),
            };

            if !held.contains(&holder) {
                held.push(holder);
            }
        }
    }

    held
}

/// Without the folder in the store.
fn module_name(file: &str) -> String {
    file.strip_prefix("/nix/store/")
        .and_then(|rest| rest.split_once('/'))
        .map_or(file, |(_, inside)| inside)
        .to_owned()
}

fn holders(hub: &Hub, nix: &Nix, query: &ListQuery) -> Result<ListPlaces, OwnFileError> {
    let dir = flake_folder(hub)?;
    let found = evaluated(nix, &target_of(hub)?, query)?;
    let (own, elsewhere): (Vec<_>, _) = held(&dir, &found).into_iter().partition(|each| each.own);

    let mut places: Vec<ListPlace> = own
        .into_iter()
        .map(
            |Holder {
                 option,
                 file,
                 own: _,
             }| ListPlace {
                refusal: refusal(edited(&dir, &file, &option, query)),
                file,
                option,
                fresh: false,
            },
        )
        .collect();

    places.sort_by_key(|place| !place.refusal.is_empty());
    Ok(ListPlaces { places, elsewhere })
}

fn takers(hub: &Hub, nix: &Nix, query: &ListQuery) -> Result<ListPlaces, OwnFileError> {
    let dir = flake_folder(hub)?;
    let target = target_of(hub)?;
    let found = evaluated(nix, &target, query)?;

    let system = Imports::read(hub, nix, &target, &dir)?.own_files();

    // The modules of a Home Manager user are known only through what they set.
    let mut files: Vec<String> = found
        .lists
        .iter()
        .flat_map(|list| &list.definitions)
        .filter_map(|definition| local_copy(&definition.file, &dir))
        .map(|path| shown_name(&dir, &path))
        .chain(system.iter().cloned())
        .filter(|name| name != FLAKE_FILE)
        .collect();

    files.sort_unstable();
    files.dedup();

    let options: Vec<&OptionName> = found.lists.iter().map(|list| &list.option).collect();
    let mut places = Vec::new();

    for file in files {
        // The options of a new list are those of the system.
        places.extend(
            places_in(&dir, &file, &options, query)
                .into_iter()
                .filter(|place| !place.fresh || system.contains(&place.file)),
        );
    }

    places.sort_by_key(|place| (!place.refusal.is_empty(), place.fresh));

    Ok(ListPlaces {
        places,
        elsewhere: held(&dir, &found),
    })
}

fn places_in(dir: &Path, file: &str, options: &[&OptionName], query: &ListQuery) -> Vec<ListPlace> {
    let text = match inside(dir, Path::new(file)).and_then(|file| file.read_own()) {
        Ok(text) => text,
        Err(OwnFileError::Generated(_)) => return Vec::new(),
        Err(_) => String::new(),
    };

    let mut listed: Vec<&OptionName> = options
        .iter()
        .copied()
        .filter(|option| name_in(&text, option).is_some())
        .collect();

    let fresh = listed.is_empty();

    if fresh {
        listed.extend(options.first());
    }

    listed
        .into_iter()
        .map(|option| ListPlace {
            file: file.to_owned(),
            option: option.clone(),
            fresh,
            refusal: refusal(edited(dir, file, option, query)),
        })
        .collect()
}

/// The texts of the file, and whether the package was listed only under a condition.
fn edited(
    dir: &Path,
    file: &str,
    option: &OptionName,
    query: &ListQuery,
) -> Result<(Edited, bool), OwnFileError> {
    let before = inside(dir, Path::new(file))?.read_own()?;
    let name = name_in(&before, option);

    let (after, conditional) = match query.edit {
        ListEdit::Add => {
            let name = name.as_ref().unwrap_or(option);
            (add_package(&before, name, &query.attr)?, false)
        }
        ListEdit::Remove => {
            let name = name.ok_or(EditError::NotFound)?;
            let removed = remove_package(&before, &name, &query.attr)?;
            (removed.text, removed.conditional)
        }
    };

    Ok((Edited { before, after }, conditional))
}

pub fn plan(hub: &Hub, nix: &Nix, change: &ListChange) -> Result<OwnPlan, OwnFileError> {
    let ListChange {
        query,
        option,
        file,
    } = change;

    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let found = evaluated(nix, &target, query)?;
    let (edited, conditional) = edited(&dir, file, option, query)?;
    let name = inside(&dir, Path::new(file))?.name;
    let own = file_change(nix.context(), name, edited.before, edited.after)?;

    let others: Vec<Holder> = held(&dir, &found)
        .into_iter()
        .filter(|each| each.option != *option || each.file != *file)
        .collect();

    let attr = &query.attr;

    let mut notes: Vec<String> = others
        .iter()
        .map(|other| match query.edit {
            ListEdit::Add => format!("{} already puts {attr} into {}.", other.file, other.option),
            ListEdit::Remove => format!(
                "{attr} stays installed, because {} puts it into {}.",
                other.file, other.option
            ),
        })
        .collect();

    if conditional {
        notes.push(format!(
            "The file lists {attr} only under a condition. Other hosts that import the file may not have had it."
        ));
    }

    let broken = found
        .lists
        .iter()
        .any(|list| list.option == *option && list.holds.is_none());

    let expected = if broken {
        Expected::WasBroken
    } else {
        Expected::Package {
            attr: attr.clone(),
            listed: match query.edit {
                ListEdit::Add => true,
                ListEdit::Remove => others.iter().any(|other| other.option == *option),
            },
        }
    };

    Ok(one_setting(
        option,
        own,
        &Imports::read(hub, nix, &target, &dir)?,
        (expected, notes),
    ))
}

/// `true` when the list of the option holds the package.
pub fn package_value(
    nix: &Nix,
    target: &Target,
    option: &OptionName,
    attr: &PackageAttr,
) -> Result<Value, EvalError> {
    let found = package_lists(nix, target, attr, core::slice::from_ref(option))?;
    let holds = found.lists.first().and_then(|list| list.holds);
    Ok(holds.map_or_else(|| json!({ ERROR_KEY: true }), Value::Bool))
}

#[cfg(test)]
mod tests;
