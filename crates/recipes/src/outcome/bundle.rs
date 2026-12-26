use std::collections::BTreeSet;

use drakeflake_render::{OptionName, PackageAttr, UserName};
use drakeflake_state::{ManagedOption, ManagedState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageMove {
    pub attr: PackageAttr,
    pub home: Option<UserName>,
    pub add: bool,
}

/// What the changes list stages as a whole or not at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bundle {
    /// `None` takes the option out of the generated file.
    pub options: Vec<(OptionName, Option<ManagedOption>)>,
    pub packages: Vec<PackageMove>,
}

impl Bundle {
    #[must_use = "only looks at the bundle"]
    pub const fn is_empty(&self) -> bool {
        self.options.is_empty() && self.packages.is_empty()
    }

    pub(super) fn between(plan: &ManagedState, then: &ManagedState) -> Self {
        let set = then
            .options
            .iter()
            .filter(|(name, option)| plan.options.get(*name) != Some(*option))
            .map(|(name, option)| (name.clone(), Some(option.clone())));

        let unset = plan
            .options
            .keys()
            .filter(|name| !then.options.contains_key(*name))
            .map(|name| (name.clone(), None));

        let (before, after) = (packages(plan), packages(then));

        let packages = after
            .difference(&before)
            .map(|package| (package, true))
            .chain(before.difference(&after).map(|package| (package, false)))
            .map(|((home, attr), add)| PackageMove {
                attr: (*attr).clone(),
                home: home.cloned(),
                add,
            })
            .collect();

        Self {
            options: set.chain(unset).collect(),
            packages,
        }
    }
}

pub fn packages(state: &ManagedState) -> BTreeSet<(Option<&UserName>, &PackageAttr)> {
    let system = state.packages.iter().map(|attr| (None, attr));

    let homes = state
        .home_packages
        .iter()
        .flat_map(|(user, attrs)| attrs.iter().map(move |attr| (Some(user), attr)));

    system.chain(homes).collect()
}
