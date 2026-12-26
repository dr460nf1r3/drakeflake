use std::collections::BTreeMap;

use drakeflake_file::{PatchText, customised};
use drakeflake_flake::{
    CUSTOMISED_BASE, ChosenPackage, FlakeError, Nix, Rebuilds, Standing, Target, customised_file,
    customised_rebuilds, customised_standing, evaluate_customised, fetch_customised,
};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Argument, ArgumentName, CustomScope, Customisation, ManagedState};

use crate::error::TrialError;

/// More evaluations take longer than looking at the arguments.
const MAX_SUSPECTS: usize = 8;

/// Evaluates the package without building it, and with an overlay also the system. A changed source is
/// downloaded, which proves its hash. Returns what the overlay changes.
pub fn verify(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    custom: &Customisation,
) -> Result<Option<Rebuilds>, TrialError> {
    let package = expression(custom, PatchText::Empty)?;
    let Err(error) = evaluate_customised(nix, target, attr, &package) else {
        let rebuilds = match custom.scope {
            CustomScope::Package => None,
            CustomScope::Overlay => {
                Some(customised_rebuilds(nix, target, attr, &package).map_err(TrialError::System)?)
            }
        };

        if custom.source.is_some() {
            fetch_customised(nix, target, attr, &package).map_err(TrialError::Source)?;
        }

        return Ok(rebuilds);
    };

    if error.is_cancelled() || error.is_timeout() {
        return Err(TrialError::Nix(None, error));
    }

    if let Some(name) = unexpected(custom, &error) {
        return Err(TrialError::Nix(Some(name.clone()), error));
    }

    for (name, argument) in custom.arguments.iter().take(MAX_SUSPECTS) {
        let alone = expression(&only(name, argument), PatchText::Empty)?;

        if let Err(reason) = evaluate_customised(nix, target, attr, &alone) {
            let blamed = (!reason.is_cancelled() && !reason.is_timeout()).then(|| name.clone());
            return Err(TrialError::Nix(blamed, reason));
        }
    }

    Err(TrialError::Nix(None, error))
}

/// The text of a file that builds the package alone.
pub fn test_file(
    target: &Target,
    attr: &PackageAttr,
    custom: &Customisation,
) -> Result<String, TrialError> {
    let package = expression(custom, PatchText::Inline)?;
    customised_file(target, attr, &package).map_err(|error| TrialError::Nix(None, error))
}

/// How the customised packages are doing in this nixpkgs, for example after an update.
/// `None` for a package that is gone.
pub fn standing(
    nix: &Nix,
    target: &Target,
    state: &ManagedState,
) -> Result<BTreeMap<PackageAttr, Option<Standing>>, FlakeError> {
    let chosen: BTreeMap<&PackageAttr, ChosenPackage<'_>> = state
        .customised
        .iter()
        .map(|(attr, custom)| {
            let chosen = ChosenPackage {
                arguments: custom.arguments.keys().map(ArgumentName::as_str).collect(),
                version: custom.source.as_ref().map(|source| source.version.as_str()),
            };

            (attr, chosen)
        })
        .collect();

    if chosen.is_empty() {
        return Ok(BTreeMap::new());
    }

    customised_standing(nix, target, &chosen)
}

fn expression(custom: &Customisation, patches: PatchText<'_>) -> Result<String, TrialError> {
    customised(CUSTOMISED_BASE, custom, patches, "").map_err(TrialError::Render)
}

fn only(name: &ArgumentName, argument: &Argument) -> Customisation {
    Customisation {
        arguments: BTreeMap::from([(name.clone(), argument.clone())]),
        ..Customisation::default()
    }
}

/// Nix names an argument that the function does not take.
fn unexpected<'a>(custom: &'a Customisation, error: &FlakeError) -> Option<&'a ArgumentName> {
    let text = error.to_string();
    let (_, rest) = text.split_once("called with unexpected argument '")?;
    let (name, _) = rest.split_once('\'')?;

    custom
        .arguments
        .keys()
        .find(|argument| argument.as_str() == name)
}

#[cfg(test)]
mod tests;
