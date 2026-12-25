use std::sync::Arc;

use drakeflake_closure::{System, Timeline};
use drakeflake_config::Systems;

use super::busy::remember;
use super::error::state_failure;
use super::generations::{Generation, list_for};
use super::{Capabilities, GenerationsMsg, Hub, cleanup, history};

pub fn load_generations(owner: &Arc<Hub>) {
    let epoch = owner.session().target_epoch();

    owner.spawn_background("generations", move |hub, _| {
        let found = generations_of(hub.capabilities());

        hub.post_about_target(epoch, |mail| {
            mail.generations.post(GenerationsMsg::Generations(found));
        });
    });
}

pub(super) fn generations_of(can: Capabilities) -> Vec<Generation> {
    if can.generations {
        remember(&Systems::read());
        list_for(can.kind)
    } else {
        Vec::new()
    }
}

pub fn load_timeline(owner: &Arc<Hub>) {
    owner.spawn_background("timeline", |hub, nix| {
        let _activity = hub
            .console()
            .activity("timeline", "Reading the packages of every generation…");

        let can = hub.capabilities();
        let systems = if can.generations {
            list_for(can.kind)
        } else {
            Vec::new()
        };

        let found = Timeline::read(
            nix.context(),
            systems
                .into_iter()
                .map(|generation| System {
                    id: generation.id,
                    date: generation.date,
                    path: generation.path,
                })
                .collect(),
        );

        hub.mail.generations.post(GenerationsMsg::Timeline(found));
    });
}

pub fn load_usage(owner: &Arc<Hub>) {
    owner.spawn_background("store-usage", |hub, _| {
        hub.mail
            .generations
            .post(GenerationsMsg::Usage(cleanup::usage(
                hub.capabilities().kind,
            )));
    });
}

pub fn load_history(owner: &Arc<Hub>) {
    owner.spawn_background("history", |hub, _| {
        hub.mail
            .generations
            .post(GenerationsMsg::History(history_entries(hub)));
    });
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
