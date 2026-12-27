use std::collections::BTreeSet;

use drakeflake_file::{ChangeKey, EntryChange, Exception, Owner, StagedChanges};
use drakeflake_render::{PackageAttr, SpecialisationName};
use drakeflake_state::{EVERY_UNFREE, ManagedState};

use super::rows::{ChangeRow, ManagedRow};

pub(super) fn user_rows<'a>(
    changes: &'a StagedChanges,
    scope: Option<&'a SpecialisationName>,
) -> impl Iterator<Item = ChangeRow> + 'a {
    changes.of_users().map(move |(owner, attr, change)| {
        let user = owner.user().map(ToString::to_string);

        ChangeRow {
            key: owner.key(attr.clone()).within(scope).to_string(),
            kind: "package".to_owned(),
            name: attr.to_string(),
            change_type: action(change).to_owned(),
            specialisation: scope.map(ToString::to_string).unwrap_or_default(),
            user: user.unwrap_or_default(),
            ..ChangeRow::default()
        }
    })
}

pub(super) fn exception_rows(changes: &StagedChanges) -> impl Iterator<Item = ChangeRow> + '_ {
    changes
        .exceptions()
        .map(|(exception, name, change)| ChangeRow {
            key: ChangeKey::Allow(name.to_owned()).to_string(),
            kind: exception.as_str().to_owned(),
            name: name.to_owned(),
            change_type: action(change).to_owned(),
            ..ChangeRow::default()
        })
}

pub(super) const fn action(change: EntryChange) -> &'static str {
    match change {
        EntryChange::Add => "add",
        EntryChange::Remove => "remove",
    }
}

pub(super) fn managed_users<'a>(
    specialisation: &'a str,
    state: &'a ManagedState,
) -> impl Iterator<Item = ManagedRow<'a>> {
    let homes = state
        .home_packages
        .iter()
        .map(|(user, packages)| (Owner::Home(user.clone()), packages));

    let users = state
        .user_packages
        .iter()
        .map(|(user, packages)| (Owner::User(user.clone()), packages));

    homes
        .chain(users)
        .flat_map(move |(owner, packages)| managed_of(specialisation, &owner, packages))
}

fn managed_of<'a>(
    specialisation: &'a str,
    owner: &Owner,
    packages: &'a BTreeSet<PackageAttr>,
) -> impl Iterator<Item = ManagedRow<'a>> + use<'a> {
    let place = if specialisation.is_empty() {
        owner.to_string()
    } else {
        format!("{specialisation}/{owner}")
    };

    packages.iter().map(move |attr| ManagedRow {
        kind: "package",
        name: attr.as_str().into(),
        value: String::new(),
        specialisation,
        place: place.clone(),
        adds: false,
    })
}

pub(super) fn managed_exceptions(state: &ManagedState) -> impl Iterator<Item = ManagedRow<'_>> {
    let every = state.allows_every_unfree().then_some(EVERY_UNFREE);
    let unfree = every
        .into_iter()
        .chain(state.unfree_names())
        .map(|name| (Exception::of_unfree(name), name));

    let insecure = state
        .permitted_insecure
        .iter()
        .map(|name| (Exception::Insecure, name.as_str()));

    unfree.chain(insecure).map(|(exception, name)| ManagedRow {
        kind: exception.as_str(),
        name: name.into(),
        value: String::new(),
        specialisation: "",
        place: String::new(),
        adds: false,
    })
}
