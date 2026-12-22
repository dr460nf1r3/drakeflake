use drakeflake_exec::Context;
use drakeflake_fleet::{Colmena, FleetError, Version};

use super::FleetProblem;

/// Asks `colmena` for its version. One that is too old or cannot be read is refused.
pub fn supported_version(colmena: &Colmena, context: &Context) -> Result<Version, FleetProblem> {
    let version = colmena.version(context).map_err(|error| {
        if let FleetError::UnknownVersion(found) = error {
            FleetProblem::Outdated(found)
        } else {
            FleetProblem::Colmena(error)
        }
    })?;

    if version.is_supported() {
        Ok(version)
    } else {
        Err(FleetProblem::Outdated(version.to_string()))
    }
}
