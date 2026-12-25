use std::collections::BTreeMap;

use drakeflake_file::{PatchText, customised};
use drakeflake_flake::{
    CUSTOMISED_BASE, FlakeError, Nix, Rebuilds, Target, customised_file, customised_rebuilds,
    evaluate_customised, missing_arguments,
};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Argument, ArgumentName, CustomScope, Customisation, ManagedState};

use crate::error::TrialError;

/// More evaluations take longer than looking at the arguments.
const MAX_SUSPECTS: usize = 8;

/// Evaluates the package without building it, and with an overlay also the system. Returns what the overlay changes.
pub fn verify(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    custom: &Customisation,
) -> Result<Option<Rebuilds>, TrialError> {
    let package = expression(custom, PatchText::Empty)?;
    let Err(error) = evaluate_customised(nix, target, attr, &package) else {
        return match custom.scope {
            CustomScope::Package => Ok(None),
            CustomScope::Overlay => customised_rebuilds(nix, target, attr, &package)
                .map(Some)
                .map_err(TrialError::System),
        };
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

/// The arguments each package lost since it was customised, for example after an update.
/// `None` for a package that is gone.
pub fn vanished_arguments(
    nix: &Nix,
    target: &Target,
    state: &ManagedState,
) -> Result<BTreeMap<PackageAttr, Option<Vec<String>>>, FlakeError> {
    let wanted: BTreeMap<&PackageAttr, Vec<&str>> = state
        .customised
        .iter()
        .map(|(attr, custom)| {
            let names = custom.arguments.keys().map(ArgumentName::as_str);
            (attr, names.collect())
        })
        .collect();

    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }

    let mut missing = missing_arguments(nix, target, &wanted)?;
    missing.retain(|_, names| names.as_ref().is_none_or(|names| !names.is_empty()));
    Ok(missing)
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
