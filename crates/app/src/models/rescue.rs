use std::sync::Arc;

use drakeflake_git::Revision;
use drakeflake_impact::Impact;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::rescue::undo::{self, Review};
use crate::hub::rescue::{self, ListedSave, Rescue, RescueMsg};
use crate::hub::{Hub, Request, Upstream, lock};
use crate::models::file_changes::change_rows;
use crate::models::impact::impact_json;
use crate::models::relay::{Relay, SystemNote};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct RescueModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    /// Stays after the older generation became the default, since the saves can still be undone.
    found: Option<Box<Rescue>>,
    /// The machine runs an older generation than the default one.
    active: bool,
    loading: Request,
    impact: Option<Box<Impact>>,
    comparing: Request,
    review: Option<Review>,
    reviewing: Request,
    /// Why the last undo did not work.
    problem: String,
    undone: bool,
}

impl RescueModel {
    pub fn new(hub: Arc<Hub>, relay: Arc<Relay>) -> Self {
        Self {
            hub,
            relay,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: RescueMsg) {
        match message {
            RescueMsg::Reset => {
                *self = Self::new(Arc::clone(&self.hub), Arc::clone(&self.relay));
            }
            RescueMsg::Loaded(reply) => {
                if let Some(found) = self.loading.answer(reply) {
                    self.active = found.is_some();

                    if let Some(found) = found {
                        self.replace(found);
                    }
                }
            }
            RescueMsg::Impact(reply) => self.impact = self.comparing.answer(reply),
            RescueMsg::Review(reply) => self.review = self.reviewing.answer(reply),
            RescueMsg::Undone(Ok(())) => {
                self.undone = true;
                self.reload();
            }
            RescueMsg::Undone(Err(reason)) => self.problem = reason,
        }
    }

    fn replace(&mut self, found: Box<Rescue>) {
        let is_other = self
            .found
            .as_ref()
            .is_some_and(|old| old.start != found.start);

        self.found = Some(found);

        if is_other && self.impact.take().is_some() {
            self.load_impact();
        }
    }

    /// Git changed the files, so the flake loads again as after a pull.
    fn reload(&self) {
        if let Some(target) = self.hub.target() {
            lock::load(&self.hub, target.flake, Upstream::Skip);
        }

        self.relay.system.post(SystemNote::Reload);
    }
}

#[qobject]
impl RescueModel {
    qproperty!("state", Read = state, Notify = state_changed);
    qproperty!("active", Read = active, Notify = state_changed);
    qproperty!("impact", Read = impact, Notify = state_changed);
    qproperty!("comparing", Read = comparing, Notify = state_changed);
    qproperty!("impact_error", Read = impact_error, Notify = state_changed);
    qproperty!("review", Read = review, Notify = state_changed);
    qproperty!("reviewing", Read = reviewing, Notify = state_changed);
    qproperty!("refusal", Read = refusal, Notify = state_changed);
    qproperty!("problem", Read = problem, Notify = state_changed);
    qproperty!("undone", Read = undone, Notify = state_changed);

    pub fn state(&self) -> Value {
        self.found
            .as_ref()
            .map_or(Value::Null, |found| state_json(found))
    }

    pub const fn active(&self) -> bool {
        self.active
    }

    pub fn impact(&self) -> Value {
        self.impact
            .as_ref()
            .map_or(Value::Null, |impact| impact_json(impact))
    }

    pub const fn comparing(&self) -> bool {
        self.comparing.is_running()
    }

    pub fn impact_error(&self) -> String {
        self.comparing.error()
    }

    pub fn review(&self) -> Value {
        self.review
            .as_ref()
            .map_or_else(|| json!([]), |review| change_rows(review.files.iter()))
    }

    pub const fn reviewing(&self) -> bool {
        self.reviewing.is_running()
    }

    pub fn refusal(&self) -> String {
        self.reviewing.error()
    }

    pub fn problem(&self) -> String {
        self.problem.clone()
    }

    pub const fn undone(&self) -> bool {
        self.undone
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().rescue.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&mut self) {
        self.loading.ask((), rescue::load(&self.hub));
    }

    #[qslot]
    pub fn load_impact(&mut self) {
        if let Some(found) = &self.found {
            self.comparing
                .ask((), rescue::load_impact(&self.hub, &found.start));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn not_now(&mut self) {
        if let Some(found) = &mut self.found {
            found.start.remember_asked();
            found.asked = true;
            self.state_changed();
        }
    }

    /// The last save of the default generation, or every save since the started one.
    #[qslot]
    pub fn start_review(&mut self, everything: bool) {
        let saves = self.found.iter().flat_map(|found| &found.saves);
        let hash = |save: &ListedSave| save.commit.hash.clone();

        let commits: Vec<String> = if everything {
            saves.map(hash).collect()
        } else {
            saves
                .filter(|save| save.in_default)
                .take(1)
                .map(hash)
                .collect()
        };

        self.review = None;
        self.problem.clear();
        self.reviewing.ask((), undo::review(&self.hub, commits));
        self.state_changed();
    }

    #[qslot]
    pub fn undo(&mut self) {
        let (Some(found), Some(review)) = (&self.found, self.review.take()) else {
            return;
        };

        self.undone = false;
        self.problem = undo::start(&self.hub, found.start.clone(), review.commits)
            .err()
            .map_or_else(String::new, |error| error.to_string());
        self.state_changed();
    }
}

fn state_json(found: &Rescue) -> Value {
    let (from, to) = found.commits.clone().unwrap_or_default();

    json!({
        "generation": found.start.generation,
        "default_generation": found.start.default_generation,
        "asked": found.asked,
        "started": found.started,
        "default": found.default,
        "saves": found.saves.iter().map(save_json).collect::<Vec<_>>(),
        "others": found.others.iter().map(commit_json).collect::<Vec<_>>(),
        "from": from,
        "to": to,
    })
}

fn save_json(save: &ListedSave) -> Value {
    json!({
        "commit": commit_json(&save.commit),
        "body": save.body,
        "in_default": save.in_default,
    })
}

fn commit_json(commit: &Revision) -> Value {
    json!({
        "short": commit.short,
        "subject": commit.subject,
        "date": commit.date,
    })
}

#[cfg(test)]
mod tests;
