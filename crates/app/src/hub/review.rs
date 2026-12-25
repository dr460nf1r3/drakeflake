use std::sync::Arc;

use drakeflake_state::ManagedState;

use super::operations::Operation;
use super::{Hub, HubError, Mode};

pub fn start(hub: &Arc<Hub>, plan: ManagedState, mode: Mode) -> Result<(), HubError> {
    if !matches!(mode, Mode::Switch | Mode::Boot | Mode::Test) {
        return Err(HubError::invalid(
            "Only switch, boot and test can be reviewed",
        ));
    }

    log::info!("review and apply started ({})", mode.verb());
    hub.spawn_exclusive(Operation::ReviewApply, move |run| {
        run.save_and_rebuild(&plan, mode, |run, target| {
            run.rebuild_with_review(target, mode)
        })
    })
}

#[cfg(test)]
mod tests;
