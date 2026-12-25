use core::fmt;
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_plan::{WritePlan, resolve_parent};
use drakeflake_state::ManagedState;
use log::{debug, error, info};

use crate::direct::apply_direct;
use crate::elevated::write_elevated;
use crate::error::{FileError, UnreadableState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WriteMethod {
    Direct,
    Elevated,
}

impl fmt::Display for WriteMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Direct => "direct",
            Self::Elevated => "elevated",
        })
    }
}

pub fn write_files(
    exec: &Context,
    plan: &WritePlan,
    helper: Option<&Path>,
) -> Result<WriteMethod, FileError> {
    let result = check_settings(plan).and_then(|()| write_checked(exec, plan, helper));

    match &result {
        Ok(method) => info!(
            "write plan applied ({method}): {} files written, {} removed",
            plan.write.len(),
            plan.remove.len()
        ),
        Err(err) => error!("cannot apply write plan: {err}"),
    }

    result
}

/// The helper does not read the settings, so no plan reaches a writer without this check.
fn check_settings(plan: &WritePlan) -> Result<(), FileError> {
    for (path, text) in &plan.write {
        ManagedState::parse(text).map_err(|source| {
            FileError::State(UnreadableState {
                path: resolve_parent(path).unwrap_or_else(|_| path.clone()),
                source,
            })
        })?;
    }

    Ok(())
}

fn write_checked(
    exec: &Context,
    plan: &WritePlan,
    helper: Option<&Path>,
) -> Result<WriteMethod, FileError> {
    let direct = plan
        .clone()
        .validate_local()
        .map_err(FileError::Refused)
        .and_then(|validated| apply_direct(&validated).map_err(FileError::Write));

    match direct {
        Ok(()) => Ok(WriteMethod::Direct),
        // Also a target that validation could not read: root may.
        Err(err) if err.is_permission_denied() => {
            debug!("direct write denied ({err}), elevating through the helper");
            write_elevated(exec, plan, helper)
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests;
