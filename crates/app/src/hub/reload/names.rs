use std::collections::{BTreeMap, BTreeSet};

use drakeflake_file::ModuleKind;
use drakeflake_render::{OptionName, PackageAttr, UserName, render_attr_name};
use drakeflake_state::{CustomScope, Customisation, ManagedState, Origin};

pub(in crate::hub) const HOME_PREFIX: &str = "home-manager.users.";
pub(super) const HOME_USERS: &str = "home-manager.users";

type UserPackages = BTreeMap<UserName, BTreeSet<PackageAttr>>;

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
    kind: ModuleKind,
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

    let lists = |state: &ManagedState| {
        !state.packages.is_empty() || !state.pinned.is_empty() || !state.customised.is_empty()
    };

    let changed = previous.packages != applied.packages
        || previous.pinned != applied.pinned
        || previous.customised != applied.customised
        || (!applied.pinned.is_empty() && previous.sources != applied.sources);

    if changed || (moved && (lists(previous) || lists(applied))) {
        names.insert(kind.packages_path().into());
    }

    // The list of a user names the package, and the definition of the package stands elsewhere.
    let customised =
        |attr: &PackageAttr| previous.customised.get(attr) != applied.customised.get(attr);

    let list_changed = |old: Option<&BTreeSet<PackageAttr>>, new: Option<&BTreeSet<_>>| {
        moved || old != new || new.into_iter().flatten().any(customised)
    };

    let homes = (&previous.home_packages, &applied.home_packages);
    let users =
        changed_users(homes, list_changed).map(|user| format!("{HOME_PREFIX}{user}.home.packages"));

    let others = changed_users(
        (&previous.user_packages, &applied.user_packages),
        list_changed,
    )
    .map(|user| format!("users.users.{user}.packages"));

    names.extend(users.chain(others).map(OptionName::from));

    let exceptions = previous.allowance_count() + applied.allowance_count() > 0;
    let same = previous.allowed_unfree == applied.allowed_unfree
        && previous.permitted_insecure == applied.permitted_insecure;

    if exceptions && (moved || !same) {
        names.insert("nixpkgs.config".into());
    }

    names
}

fn changed_users<'a>(
    (previous, applied): (&'a UserPackages, &'a UserPackages),
    changed: impl Fn(Option<&BTreeSet<PackageAttr>>, Option<&BTreeSet<PackageAttr>>) -> bool,
) -> impl Iterator<Item = String> {
    let users: BTreeSet<&UserName> = previous.keys().chain(applied.keys()).collect();

    users
        .into_iter()
        .filter(move |user| changed(previous.get(*user), applied.get(*user)))
        .map(|user| render_attr_name(user.as_str()))
}

/// Any option can hold a package that depends on the one an overlay changes.
pub(super) fn same_overlays(previous: &ManagedState, applied: &ManagedState) -> bool {
    overlays(previous).eq(overlays(applied))
}

fn overlays(state: &ManagedState) -> impl Iterator<Item = (&PackageAttr, &Customisation)> {
    state
        .customised
        .iter()
        .filter(|(_, custom)| custom.scope == CustomScope::Overlay)
}

/// A module of another source can set any option.
pub(super) fn same_modules(previous: &ManagedState, applied: &ManagedState) -> bool {
    let pin = |state: &ManagedState| state.sources.get(&Origin::Hardware).cloned();

    previous.modules == applied.modules
        && previous.flake_modules == applied.flake_modules
        && pin(previous) == pin(applied)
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
