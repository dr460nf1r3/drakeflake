use std::path::Path;
use std::sync::Arc;

use drakeflake_closure::{System, Timeline};
use drakeflake_config::Systems;

use super::busy::remember;
use super::error::state_failure;
use super::generations::{PROFILES, list_generations};
use super::{GenerationsMsg, Hub, cleanup, history};

pub fn load_generations(owner: &Arc<Hub>) {
    owner.spawn_background("generations", |hub, _| {
        let found = if hub.capabilities().generations {
            remember(&Systems::read());
            list_generations(Path::new(PROFILES))
        } else {
            Vec::new()
        };

        hub.mail
            .generations
            .post(GenerationsMsg::Generations(found));
    });
}

pub fn load_timeline(owner: &Arc<Hub>) {
    owner.spawn_background("timeline", |hub, nix| {
        let _activity = hub
            .console()
            .activity("timeline", "Reading the packages of every generation…");

        let systems = if hub.capabilities().generations {
            list_generations(Path::new(PROFILES))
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
            .post(GenerationsMsg::Usage(cleanup::usage()));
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

    match drakeflake_file::load_state(&entry) {
        Ok(current) => history::list_history(&entry, &current),
        Err(error) => {
            hub.log_warn(format!("History is not shown: {}", state_failure(&error)));
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests;
