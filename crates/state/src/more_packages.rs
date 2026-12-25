//! Packages of single users, and what `nixpkgs.config` lets through.

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_render::{PackageAttr, UserName};

use crate::state::ManagedState;

/// The entry of `allowed_unfree` for all of them.
pub const EVERY_UNFREE: &str = "*";

/// The entry of `allowed_unfree` that writes the names as this mergeable list, not as a function.
pub const UNFREE_LIST: &str = "allowUnfreePackages";

impl ManagedState {
    pub fn unfree_names(&self) -> impl Iterator<Item = &str> {
        self.allowed_unfree
            .iter()
            .map(String::as_str)
            .filter(|name| ![EVERY_UNFREE, UNFREE_LIST].contains(name))
    }

    #[must_use = "only reads the state"]
    pub fn allows_every_unfree(&self) -> bool {
        self.allowed_unfree.contains(EVERY_UNFREE)
    }

    #[must_use = "only counts"]
    pub fn allowance_count(&self) -> usize {
        self.unfree_names().count()
            + usize::from(self.allows_every_unfree())
            + self.permitted_insecure.len()
    }

    /// Every package of the nixpkgs of the system, once per place it is added to.
    pub fn every_package(&self) -> impl Iterator<Item = &PackageAttr> {
        let inner = self.specialisations.values().flat_map(Self::own_packages);
        self.own_packages().chain(inner)
    }

    fn own_packages(&self) -> impl Iterator<Item = &PackageAttr> {
        self.packages
            .iter()
            .chain(self.home_packages.values().flatten())
            .chain(self.user_packages.values().flatten())
    }
}

pub fn count(users: &BTreeMap<UserName, BTreeSet<PackageAttr>>) -> usize {
    users.values().map(BTreeSet::len).sum()
}

#[cfg(test)]
mod tests;
