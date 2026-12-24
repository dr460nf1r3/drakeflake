use std::collections::{BTreeMap, BTreeSet};

use drakeflake_file::PACKAGES_PATH;
use drakeflake_plan::{ManagedState, Origin};
use drakeflake_render::{OptionName, UserName};

pub(in crate::hub) const HOME_PREFIX: &str = "home-manager.users.";
pub(super) const HOME_USERS: &str = "home-manager.users";

/// Whether the write put the generated files somewhere new, which changes every option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Moved,
    Same,
}

pub(super) fn changed_options(
    previous: &ManagedState,
    applied: &ManagedState,
    layout: Layout,
) -> BTreeSet<OptionName> {
    let moved = layout == Layout::Moved;
    let differs =
        |name: &OptionName| moved || previous.options.get(name) != applied.options.get(name);

    let mut names: BTreeSet<OptionName> = previous
        .options
        .keys()
        .chain(applied.options.keys())
        .filter(|name| differs(name))
        .cloned()
        .collect();

    let lists = |state: &ManagedState| !state.packages.is_empty() || !state.pinned.is_empty();
    let changed = previous.packages != applied.packages
        || previous.pinned != applied.pinned
        || (!applied.pinned.is_empty() && previous.sources != applied.sources);

    if changed || (moved && (lists(previous) || lists(applied))) {
        names.insert(PACKAGES_PATH.into());
    }

    names
}

/// A module of nixos-hardware can set any option.
pub(super) fn same_modules(previous: &ManagedState, applied: &ManagedState) -> bool {
    let pin = |state: &ManagedState| state.sources.get(&Origin::Hardware).cloned();

    previous.modules == applied.modules && pin(previous) == pin(applied)
}

pub(super) fn split_names(
    names: BTreeSet<OptionName>,
) -> (Vec<OptionName>, BTreeMap<UserName, Vec<OptionName>>) {
    let mut system = Vec::new();
    let mut homes: BTreeMap<UserName, Vec<OptionName>> = BTreeMap::new();

    for name in names {
        let user = name
            .as_str()
            .starts_with(HOME_PREFIX)
            .then(|| {
                drakeflake_render::split_option_name(name.as_str())
                    .into_iter()
                    .nth(2)
            })
            .flatten();

        if let Some(user) = user {
            homes.entry(UserName::from(user)).or_default().push(name);
        } else {
            system.push(name);
        }
    }

    if !homes.is_empty() && !system.iter().any(|name| name == HOME_USERS) {
        system.push(HOME_USERS.into());
    }

    (system, homes)
}
