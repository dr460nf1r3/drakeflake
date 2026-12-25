use std::collections::BTreeSet;

use drakeflake_config::LayoutConfig;
use drakeflake_render::{NixValue, PackageAttr, render_attr_name, render_list, split_option_name};
use drakeflake_state::{ManagedState, Priority, UNFREE_LIST};

use super::customised::{customised_binding, customised_package, package};
use super::{Placed, Scope, all, parts_from};
use crate::error::FileError;
use crate::layout::file_for;
use crate::module::Setting;
use crate::option::{Lines, ManagedOptionExt as _, RenderedValue, apply_over};

/// The packages of single users, and the exceptions in `nixpkgs.config`.
pub fn more_packages(
    scope: Scope<'_>,
    layout: &LayoutConfig,
    folder: Option<&str>,
) -> Result<Vec<Placed>, Vec<FileError>> {
    let configuration = scope.specialisation.map_or(scope.state, |inner| inner.base);
    let homes = scope.state.home_packages.iter().map(|(user, packages)| {
        let user = render_attr_name(user.as_str());
        (format!("home-manager.users.{user}.home.packages"), packages)
    });

    let users = scope.state.user_packages.iter().map(|(user, packages)| {
        let user = render_attr_name(user.as_str());
        (format!("users.users.{user}.packages"), packages)
    });

    let mut placed = exceptions(scope, layout);
    let mut errors = Vec::new();

    for (option, packages) in homes.chain(users) {
        match package_list(configuration, packages) {
            Ok(list) => {
                let base = scope.specialisation.and_then(|inner| {
                    let option = inner.base.options.get(option.as_str())?;
                    Some(option.effective_priority())
                });

                let list = apply_over(Priority::Merge, base, list);
                let mut list = setting(scope, layout, &option, list);

                if packages
                    .iter()
                    .any(|attr| customised_package(configuration, attr).is_some())
                {
                    let root = parts_from(list.file.as_deref(), folder);

                    match customised_binding(configuration, &root) {
                        Ok(binding) => list.bindings.extend(binding),
                        Err(error) => errors.push(error),
                    }
                }

                placed.push(list);
            }
            Err(mut failed) => errors.append(&mut failed),
        }
    }

    if errors.is_empty() {
        Ok(placed)
    } else {
        Err(errors)
    }
}

fn package_list(
    configuration: &ManagedState,
    packages: &BTreeSet<PackageAttr>,
) -> Result<String, Vec<FileError>> {
    let expressions = packages.iter().map(|attr| {
        customised_package(configuration, attr).map_or_else(|| package(attr).map(NixValue::Raw), Ok)
    });

    all(expressions).map(|expressions| render_list(&expressions))
}

/// Never with a priority: nixpkgs would take the wrapper for the value.
fn exceptions(scope: Scope<'_>, layout: &LayoutConfig) -> Vec<Placed> {
    let state = scope.state;
    let names: Vec<&str> = state.unfree_names().collect();
    let insecure: Vec<&str> = state
        .permitted_insecure
        .iter()
        .map(String::as_str)
        .collect();

    let mut placed = Vec::new();

    let mut write = |name: &str, value: String| {
        let option = format!("nixpkgs.config.{name}");
        placed.push(setting(scope, layout, &option, value));
    };

    if state.allows_every_unfree() {
        write("allowUnfree", "true".to_owned());
    }

    if !names.is_empty() {
        let list = strings(&names);

        if state.allowed_unfree.contains(UNFREE_LIST) {
            write(UNFREE_LIST, list);
        } else {
            let predicate = format!("pkg: builtins.elem (lib.getName pkg) {list}");
            write("allowUnfreePredicate", predicate);
        }
    }

    if !insecure.is_empty() {
        write("permittedInsecurePackages", strings(&insecure));
    }

    placed
}

fn strings(names: &[&str]) -> String {
    let names: Vec<NixValue> = names
        .iter()
        .map(|name| NixValue::Str((*name).to_owned()))
        .collect();

    render_list(&names)
}

pub fn setting(scope: Scope<'_>, layout: &LayoutConfig, option: &str, text: String) -> Placed {
    let path = scope.path(option);

    Placed {
        file: file_for(layout, &path),
        host: None,
        setting: Setting {
            path: split_option_name(&path),
            value: RenderedValue {
                text,
                lines: Lines::Indented,
            },
        },
        bindings: Vec::new(),
    }
}
