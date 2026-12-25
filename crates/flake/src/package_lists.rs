use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{OptionName, PackageAttr, split_option_name};
use serde::Deserialize;
use serde_json::json;

use crate::command::{Query, json_arg};
use crate::entries::place;
use crate::error::FlakeError;
use crate::expr::PACKAGE_LISTS;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::tree::OptionSource;

/// Where the package lists of the configuration hold one package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageLists {
    pub known: bool,
    /// nixpkgs builds it with the settings of the configuration.
    pub accepted: bool,
    pub lists: Vec<PackageList>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageList {
    pub option: OptionName,
    /// `None` when the list cannot be evaluated.
    pub holds: Option<bool>,
    pub definitions: Vec<ListDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ListDefinition {
    pub file: String,
    pub holds: bool,
}

#[derive(Deserialize)]
struct Answer {
    known: bool,
    accepted: bool,
    lists: Vec<Found>,
}

#[derive(Deserialize)]
struct Found {
    holds: Option<bool>,
    definitions: Vec<ListDefinition>,
}

type Wanted<'a> = (&'a OptionName, Vec<String>);

/// One evaluation for the system and one for each user of Home Manager in `options`.
pub fn package_lists(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    options: &[OptionName],
) -> Result<PackageLists, FlakeError> {
    let mut trees: Vec<(OptionSource, Vec<Wanted<'_>>)> = Vec::new();

    for option in options {
        let (tree, loc) = place(target.kind, split_option_name(option.as_str()));

        match trees.iter_mut().find(|(known, _)| *known == tree) {
            Some((_, wanted)) => wanted.push((option, loc)),
            None => trees.push((tree, vec![(option, loc)])),
        }
    }

    let mut all = PackageLists::default();

    for (tree, wanted) in trees {
        let user = match &tree {
            OptionSource::HomeManager(user) => Some(user),
            OptionSource::System | OptionSource::Home => None,
        };

        let locs: Vec<&Vec<String>> = wanted.iter().map(|(_, loc)| loc).collect();
        let args = json_arg(&json!({ "user": user, "attr": attr, "lists": locs }))?;
        let apply = format!("({}) {args}", tree.specialise(PACKAGE_LISTS, &[])?);

        let answer: Answer = target.eval_json(
            nix,
            &Query::new("package lists", LONG_TIMEOUT).apply(&apply),
        )?;

        all.known |= answer.known;
        all.accepted |= answer.accepted;

        all.lists.extend(
            wanted
                .into_iter()
                .zip(answer.lists)
                .map(|((option, _), found)| PackageList {
                    option: option.clone(),
                    holds: found.holds,
                    definitions: found.definitions,
                }),
        );
    }

    Ok(all)
}

#[cfg(test)]
mod tests;
