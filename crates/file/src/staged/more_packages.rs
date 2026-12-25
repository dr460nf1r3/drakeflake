//! Staged packages of single users, and staged exceptions of `nixpkgs.config`.

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_render::{PackageAttr, UserName};
use drakeflake_state::{EVERY_UNFREE, ManagedState, UNFREE_LIST};

use super::change::{EntryChange, PackageChange, PackageState};
use super::changes::StagedChanges;
use super::place::{Owner, Place};
use super::settings::StageError;

type Entries<Name> = BTreeMap<Name, EntryChange>;

/// What a package needs so that nixpkgs builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Allowance {
    /// `mergeable` when the nixpkgs of the system joins the lists of several files.
    Unfree {
        pname: String,
        mergeable: bool,
    },
    EveryUnfree,
    /// Name and version.
    Insecure(String),
}

/// Which setting of `nixpkgs.config` an entry belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exception {
    Unfree,
    EveryUnfree,
    /// No name changes, only the setting that holds the names.
    UnfreeList,
    Insecure,
}

impl Exception {
    #[must_use = "only reads the name"]
    pub fn of_unfree(name: &str) -> Self {
        match name {
            EVERY_UNFREE => Self::EveryUnfree,
            UNFREE_LIST => Self::UnfreeList,
            _ => Self::Unfree,
        }
    }

    #[must_use = "only names the exception"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unfree => "unfree",
            Self::EveryUnfree => "every-unfree",
            Self::UnfreeList => "unfree-list",
            Self::Insecure => "insecure",
        }
    }
}

impl StagedChanges {
    pub fn stage_package_at(
        &mut self,
        place: &Place,
        attr: &str,
        change: EntryChange,
        managed: &ManagedState,
    ) -> Result<(), StageError> {
        let scope = place.specialisation.as_ref();
        let managed = managed.of(scope);
        let changes = self.of_mut(scope);

        let (users, user) = match &place.owner {
            Owner::System => {
                let change = match change {
                    EntryChange::Add => PackageChange::Add,
                    EntryChange::Remove => PackageChange::Remove,
                };

                return changes.stage_package(attr, change, managed);
            }
            Owner::Home(user) => (&mut changes.home_packages, user),
            Owner::User(user) => (&mut changes.user_packages, user),
        };

        drakeflake_validate::parse_package(attr).map_err(StageError::Package)?;
        let attr = PackageAttr::from(attr.strip_prefix("pkgs.").unwrap_or(attr));

        users.entry(user.clone()).or_default().insert(attr, change);
        changes.normalize(managed);
        Ok(())
    }

    /// Also changes how the names of unfree packages are written, when nixpkgs changed since.
    pub fn stage_allowance(&mut self, allowance: Allowance, managed: &ManagedState) {
        match allowance {
            Allowance::Unfree { pname, mergeable } => {
                self.allowed_unfree.insert(pname, EntryChange::Add);

                let form = if mergeable {
                    EntryChange::Add
                } else {
                    EntryChange::Remove
                };

                self.allowed_unfree.insert(UNFREE_LIST.to_owned(), form);
            }
            Allowance::EveryUnfree => {
                self.allowed_unfree
                    .insert(EVERY_UNFREE.to_owned(), EntryChange::Add);
            }
            Allowance::Insecure(name) => {
                self.permitted_insecure.insert(name, EntryChange::Add);
            }
        }

        self.normalize(managed);
    }

    pub fn stage_allowance_removal(&mut self, name: &str, managed: &ManagedState) {
        for allowed in [&mut self.allowed_unfree, &mut self.permitted_insecure] {
            allowed.insert(name.to_owned(), EntryChange::Remove);
        }

        self.normalize(managed);
    }

    #[must_use = "only reads the state"]
    pub fn package_state_at(
        &self,
        place: &Place,
        attr: &PackageAttr,
        managed: &ManagedState,
    ) -> PackageState {
        let scope = place.specialisation.as_ref();
        let (changes, managed) = (self.of(scope), managed.of(scope));

        let (staged, managed) = match &place.owner {
            Owner::System => return changes.package_state(attr, managed),
            Owner::Home(user) => (
                changes.home_packages.get(user),
                managed.home_packages.get(user),
            ),
            Owner::User(user) => (
                changes.user_packages.get(user),
                managed.user_packages.get(user),
            ),
        };

        match staged.and_then(|staged| staged.get(attr)) {
            Some(EntryChange::Add) => PackageState::Add,
            Some(EntryChange::Remove) => PackageState::Remove,
            None if managed.is_some_and(|managed| managed.contains(attr)) => PackageState::Managed,
            None => PackageState::Untouched,
        }
    }

    pub fn of_users(&self) -> impl Iterator<Item = (Owner, &PackageAttr, EntryChange)> {
        let homes = flat(&self.home_packages)
            .map(|(user, attr, change)| (Owner::Home(user.clone()), attr, change));

        let users = flat(&self.user_packages)
            .map(|(user, attr, change)| (Owner::User(user.clone()), attr, change));

        homes.chain(users)
    }

    pub fn exceptions(&self) -> impl Iterator<Item = (Exception, &str, EntryChange)> {
        let unfree = self
            .allowed_unfree
            .iter()
            .map(|(name, change)| (Exception::of_unfree(name), name.as_str(), *change));

        let names_change = unfree
            .clone()
            .any(|(exception, _, _)| exception == Exception::Unfree);

        let unfree =
            unfree.filter(move |(kind, _, _)| !names_change || *kind != Exception::UnfreeList);

        let insecure = self
            .permitted_insecure
            .iter()
            .map(|(name, change)| (Exception::Insecure, name.as_str(), *change));

        unfree.chain(insecure)
    }

    /// Every user with a package in the file or in the staged changes.
    #[must_use = "only reads the state"]
    pub fn user_places(&self, managed: &ManagedState) -> Vec<Owner> {
        let homes: BTreeSet<&UserName> = managed
            .home_packages
            .keys()
            .chain(self.home_packages.keys())
            .collect();

        let users: BTreeSet<&UserName> = managed
            .user_packages
            .keys()
            .chain(self.user_packages.keys())
            .collect();

        homes
            .into_iter()
            .map(|user| Owner::Home(user.clone()))
            .chain(users.into_iter().map(|user| Owner::User(user.clone())))
            .collect()
    }

    /// The packages of the system and of every user that will be added.
    pub fn added_packages(&self) -> impl Iterator<Item = &PackageAttr> {
        let inner = self.specialisations.values().flat_map(Self::added_here);
        self.added_here().chain(inner)
    }

    fn added_here(&self) -> impl Iterator<Item = &PackageAttr> {
        let users = self
            .home_packages
            .values()
            .chain(self.user_packages.values());

        let of_users = users
            .flatten()
            .filter(|(_, change)| **change == EntryChange::Add)
            .map(|(attr, _)| attr);

        self.packages
            .iter()
            .filter(|(_, change)| **change == PackageChange::Add)
            .map(|(attr, _)| attr)
            .chain(of_users)
    }

    pub(super) fn plan_more(&self, plan: &mut ManagedState) {
        plan_users(&self.home_packages, &mut plan.home_packages);
        plan_users(&self.user_packages, &mut plan.user_packages);
        plan_entries(&self.allowed_unfree, &mut plan.allowed_unfree);
        plan_entries(&self.permitted_insecure, &mut plan.permitted_insecure);

        if plan.unfree_names().next().is_none() {
            plan.allowed_unfree.remove(UNFREE_LIST);
        }
    }

    pub(super) fn normalize_more(&mut self, managed: &ManagedState) {
        keep_users(&mut self.home_packages, &managed.home_packages);
        keep_users(&mut self.user_packages, &managed.user_packages);

        // Without a name left to write, the form of the list is no change.
        if self.plan(managed).unfree_names().next().is_none() {
            self.allowed_unfree.remove(UNFREE_LIST);
        }

        keep_entries(&mut self.allowed_unfree, &managed.allowed_unfree);
        keep_entries(&mut self.permitted_insecure, &managed.permitted_insecure);
    }

    pub(super) fn merge_more(&mut self, other: &mut Self) {
        for (own, restored) in [
            (&mut self.home_packages, &mut other.home_packages),
            (&mut self.user_packages, &mut other.user_packages),
        ] {
            for (user, packages) in core::mem::take(restored) {
                merge_entries(own.entry(user).or_default(), packages);
            }
        }

        for (own, restored) in [
            (&mut self.allowed_unfree, &mut other.allowed_unfree),
            (&mut self.permitted_insecure, &mut other.permitted_insecure),
        ] {
            merge_entries(own, core::mem::take(restored));
        }
    }

    pub(super) fn count_more(&self) -> usize {
        self.of_users().count() + self.exceptions().count()
    }
}

fn flat(
    users: &BTreeMap<UserName, Entries<PackageAttr>>,
) -> impl Iterator<Item = (&UserName, &PackageAttr, EntryChange)> {
    users.iter().flat_map(|(user, packages)| {
        packages
            .iter()
            .map(move |(attr, change)| (user, attr, *change))
    })
}

fn plan_users(
    staged: &BTreeMap<UserName, Entries<PackageAttr>>,
    planned: &mut BTreeMap<UserName, BTreeSet<PackageAttr>>,
) {
    for (user, packages) in staged {
        plan_entries(packages, planned.entry(user.clone()).or_default());
    }

    planned.retain(|_, packages| !packages.is_empty());
}

pub fn plan_entries<Name>(staged: &Entries<Name>, planned: &mut BTreeSet<Name>)
where
    Name: Ord + Clone,
{
    for (name, change) in staged {
        match change {
            EntryChange::Add => planned.insert(name.clone()),
            EntryChange::Remove => planned.remove(name),
        };
    }
}

fn keep_users(
    staged: &mut BTreeMap<UserName, Entries<PackageAttr>>,
    managed: &BTreeMap<UserName, BTreeSet<PackageAttr>>,
) {
    let nothing = BTreeSet::new();

    staged.retain(|user, packages| {
        keep_entries(packages, managed.get(user).unwrap_or(&nothing));
        !packages.is_empty()
    });
}

pub fn keep_entries<Name>(staged: &mut Entries<Name>, managed: &BTreeSet<Name>)
where
    Name: Ord,
{
    staged.retain(|name, change| managed.contains(name) == (*change == EntryChange::Remove));
}

pub fn merge_entries<Name>(own: &mut Entries<Name>, restored: Entries<Name>)
where
    Name: Ord,
{
    for (name, change) in restored {
        own.entry(name).or_insert(change);
    }
}
