use std::collections::{BTreeMap, BTreeSet};

use drakeflake_file::PACKAGES_PATH;
use drakeflake_plan::ManagedState;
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

    let packages = !previous.packages.is_empty() || !applied.packages.is_empty();
    if previous.packages != applied.packages || (moved && packages) {
        names.insert(PACKAGES_PATH.into());
    }

    names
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
