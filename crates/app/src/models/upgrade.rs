use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::{Fix, Notice, Problem, Target};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::editor::Location;
use crate::hub::{Basis, Hub, UpgradeMsg, UpgradeReport};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct UpgradeModel {
    hub: Arc<Hub>,
    target: Option<Target>,
    next_release: Option<String>,
    report: Option<UpgradeReport>,
    running: Option<CancelToken>,
    error: String,
}

impl UpgradeModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: UpgradeMsg) {
        match message {
            UpgradeMsg::Shown {
                target,
                next_release,
            } => {
                if target != self.target {
                    self.report = None;
                    self.error.clear();
                }

                self.target = target;
                self.next_release = next_release;
            }
            UpgradeMsg::Checked(result) => {
                self.running = None;

                match result {
                    Ok(report) => self.report = Some(report),
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.error = error.to_string(),
                }
            }
        }
    }
}

#[qobject]
impl UpgradeModel {
    qproperty!("checking", Read = checking, Notify = state_changed);
    qproperty!("next_release", Read = next_release, Notify = state_changed);
    qproperty!("basis", Read = basis, Notify = state_changed);
    qproperty!("rows", Read = rows, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);

    pub const fn checking(&self) -> bool {
        self.running.is_some()
    }

    pub fn next_release(&self) -> String {
        self.next_release.clone().unwrap_or_default()
    }

    pub fn basis(&self) -> String {
        self.report
            .as_ref()
            .map(|report| report.basis.as_str().to_owned())
            .unwrap_or_default()
    }

    pub fn rows(&self) -> Value {
        self.report
            .iter()
            .flat_map(|report| report.notices.iter().map(row))
            .collect()
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().upgrade.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&self) {
        self.hub.load_upgrade();
    }

    #[qslot]
    pub fn check(&mut self, basis: String) {
        let Some(basis) = Basis::parse(&basis) else {
            log::warn!("ignoring an upgrade check with {basis:?}");
            return;
        };

        if self.running.is_none() {
            self.error.clear();
            self.report = None;
            self.running = Some(self.hub.check_upgrade(basis));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cancel(&self) {
        if let Some(token) = &self.running {
            token.cancel();
        }
    }
}

fn row((notice, places): &(Notice, Vec<Location>)) -> Value {
    let (option, kind, to) = match &notice.problem {
        Problem::Option {
            name,
            files: _,
            fix,
        } => {
            let (kind, to) = match fix {
                Fix::Rename(to) => ("renamed", to.as_str()),
                Fix::Rewrite(to) => ("rewrite", to.as_str()),
                Fix::Remove => ("removed", ""),
                Fix::Unknown => ("unknown", ""),
            };

            (name.as_str(), kind, to)
        }
        Problem::Other => ("", "other", ""),
    };

    json!({
        "option": option,
        "kind": kind,
        "to": to,
        "text": notice.text,
        "blocks": notice.blocks,
        "places": places,
    })
}

#[cfg(test)]
mod tests;
