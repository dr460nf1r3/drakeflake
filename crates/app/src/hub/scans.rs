use std::sync::Arc;

use drakeflake_closure::{System, Timeline};
use drakeflake_config::Systems;

use super::busy::remember;
use super::error::state_failure;
use super::generations::{Generation, Listing, list_for, running_version};
use super::unapplied::is_here;
use super::{Capabilities, GenerationsMsg, Hub, Ticket, cleanup, history};

pub fn load_generations(owner: &Arc<Hub>) -> Ticket {
    owner.ask(
        "generations",
        |job| {
            let target = job.hub.target();
            let here = target.is_some_and(|target| is_here(&job.nix, &target));

            Ok(generations_of(job.hub.capabilities(), here))
        },
        |mail, reply| mail.generations.post(GenerationsMsg::Generations(reply)),
    )
}

pub(super) fn generations_of(can: Capabilities, of_this_host: bool) -> Listing {
    if can.generations {
        remember(&Systems::read());
    }

    Listing {
        version: running_version(can.kind),
        generations: listed(can),
        of_this_host,
    }
}

fn listed(can: Capabilities) -> Vec<Generation> {
    if can.generations {
        list_for(can.kind)
    } else {
        Vec::new()
    }
}

pub fn load_timeline(owner: &Arc<Hub>) -> Ticket {
    owner.ask(
        "timeline",
        |job| {
            let _activity = job
                .hub
                .console()
                .activity("timeline", "Reading the packages of every generation…");

            let systems = listed(job.hub.capabilities())
                .into_iter()
                .map(|generation| System {
                    id: generation.id,
                    date: generation.date,
                    path: generation.path,
                })
                .collect();

            Timeline::read(job.nix.context(), systems)
        },
        |mail, reply| mail.generations.post(GenerationsMsg::Timeline(reply)),
    )
}

pub fn load_usage(owner: &Arc<Hub>) -> Ticket {
    owner.ask(
        "store-usage",
        |job| Ok(cleanup::usage(job.hub.capabilities().kind)),
        |mail, reply| mail.generations.post(GenerationsMsg::Usage(reply)),
    )
}

pub fn load_history(owner: &Arc<Hub>) -> Ticket {
    owner.ask_about_target(
        "history",
        |job, _| Ok(history_entries(&job.hub)),
        |mail, reply| mail.generations.post(GenerationsMsg::History(reply)),
    )
}

fn history_entries(hub: &Hub) -> Vec<history::HistoryEntry> {
    let entry = match hub.session().managed_file() {
        Ok(entry) => entry,
        Err(error) => {
            log::debug!("no history: {error}");
            return Vec::new();
        }
    };

    match hub.session().load_managed(&entry) {
        Ok(current) => history::list_history(&entry, &current),
        Err(error) => {
            hub.log_warn(format!("History is not shown: {}", state_failure(&error)));
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests;
