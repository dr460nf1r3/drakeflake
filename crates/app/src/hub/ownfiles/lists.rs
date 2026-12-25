use std::path::Path;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_file::{Owner, Place};
use drakeflake_flake::{Nix, PackageLists, SystemKind, Target, package_lists};
use drakeflake_plan::has_generated_header;
use drakeflake_render::{OptionName, PackageAttr, render_attr_name};
use serde::Serialize;

use super::super::Hub;
use super::super::changeset::{Expected, shown_name};
use super::super::editor::local_copy;
use super::super::system::module_kind;
use super::error::{OwnFileError, refusal};
use super::files::Imported;
use super::planning::{Edited, Planning};
use super::{OwnFilesMsg, OwnPlan};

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
            mail.own_files.post(OwnFilesMsg::Lists { query, result });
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
    let planning = Planning::start(hub, nix)?;
    let files = &planning.files;
    let found = evaluated(nix, &planning.target, query)?;

    let (own, elsewhere): (Vec<_>, _) = held(files.dir(), &found)
        .into_iter()
        .partition(|each| each.own);

    let mut places: Vec<ListPlace> = own
        .into_iter()
        .map(
            |Holder {
                 option,
                 file,
                 own: _,
             }| ListPlace {
                refusal: refusal(edited(&files.named(Path::new(&file)), &option, query)),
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
    let planning = Planning::start(hub, nix)?;
    let files = &planning.files;
    let found = evaluated(nix, &planning.target, query)?;

    // The modules of a Home Manager user are known only through what they set.
    let named: Vec<Imported> = found
        .lists
        .iter()
        .flat_map(|list| &list.definitions)
        .filter_map(|definition| local_copy(&definition.file, files.dir()))
        .map(|path| files.named(&path))
        .filter(Imported::takes_settings)
        .collect();

    let mut all: Vec<&Imported> = named.iter().chain(files.takers()).collect();
    all.sort_by(|first, second| first.file.name.cmp(&second.file.name));
    all.dedup_by(|first, second| first.file.name == second.file.name);

    let options: Vec<&OptionName> = found.lists.iter().map(|list| &list.option).collect();
    let mut places = Vec::new();

    for own in all {
        // The options of a new list are those of the system.
        places.extend(
            places_in(own, &options, query)
                .into_iter()
                .filter(|place| !place.fresh || files.is_imported(&place.file)),
        );
    }

    places.sort_by_key(|place| (!place.refusal.is_empty(), place.fresh));

    Ok(ListPlaces {
        places,
        elsewhere: held(files.dir(), &found),
    })
}

fn places_in(own: &Imported, options: &[&OptionName], query: &ListQuery) -> Vec<ListPlace> {
    let mut listed: Vec<&OptionName> = options
        .iter()
        .copied()
        .filter(|option| own.may_set(option))
        .collect();

    let fresh = listed.is_empty();

    if fresh {
        listed.extend(options.first());
    }

    listed
        .into_iter()
        .map(|option| ListPlace {
            file: own.file.name.clone(),
            option: option.clone(),
            fresh,
            refusal: refusal(edited(own, option, query)),
        })
        .collect()
}

/// The new text, and whether the package was listed only under a condition.
fn edited(
    own: &Imported,
    option: &OptionName,
    query: &ListQuery,
) -> Result<(Edited, bool), OwnFileError> {
    let file = own.own()?.clone();

    let (after, conditional) = match query.edit {
        ListEdit::Add => (file.module().add_package(option, &query.attr)?, false),
        ListEdit::Remove => {
            let removed = file.module().remove_package(option, &query.attr)?;
            (removed.text, removed.conditional)
        }
    };

    Ok((Edited { file, after }, conditional))
}

pub fn plan(hub: &Hub, nix: &Nix, change: &ListChange) -> Result<OwnPlan, OwnFileError> {
    let ListChange {
        query,
        option,
        file,
    } = change;

    let planning = Planning::start(hub, nix)?;
    let found = evaluated(nix, &planning.target, query)?;
    let own = planning.files.named(Path::new(file));
    let (edited, conditional) = edited(&own, option, query)?;

    let others: Vec<Holder> = held(planning.dir(), &found)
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

    planning.one_setting(option, edited, (expected, notes))
}

#[cfg(test)]
mod tests;
