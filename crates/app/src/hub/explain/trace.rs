use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use drakeflake_explain::Place;

use super::ExplainMsg;
use super::places::location;
use crate::hub::argv::arg;
use crate::hub::editor::Location;
use crate::hub::{ConsoleMsg, Hub, HubError, Operation, Ticket};

const LOG_LINES: &str = "--lines=100";

/// Evaluates again to find the files of the flake that the error came through.
pub fn trace(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "trace",
        |job, target| {
            let found = drakeflake_flake::trace(&job.nix, target)?;
            Ok(found.map(|places| own_places(&places, target.local_dir().as_deref())))
        },
        |mail, reply| {
            mail.console
                .post(ConsoleMsg::Explain(ExplainMsg::Trace(reply)));
        },
    )
}

fn own_places(places: &[Place], flake_dir: Option<&Path>) -> Vec<Location> {
    let mut own: Vec<Location> = Vec::new();

    // The innermost position is the last one, and the closest to the mistake.
    for found in places
        .iter()
        .rev()
        .filter_map(|place| location(place, flake_dir))
    {
        if found.local && !own.contains(&found) {
            own.push(found);
        }
    }

    own
}

pub fn show_unit_log(hub: &Arc<Hub>, unit: &str, of_user: bool) -> Result<(), HubError> {
    let command: Vec<OsString> = [arg("journalctl"), arg("--no-pager"), arg(LOG_LINES)]
        .into_iter()
        .chain(of_user.then(|| arg("--user")))
        .chain([arg(format!("--unit={unit}"))])
        .collect();

    hub.spawn_exclusive(Operation::UnitLog, move |run| {
        run.in_work_dir(|dir| run.stream_command(&command, dir))
    })
}
