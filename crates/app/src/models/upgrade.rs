use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::{Fix, Notice, Problem, Target};
use drakeflake_store::{Addition, Reason};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::editor::Location;
use crate::hub::{Basis, Hub, NewOptions, UpgradeMsg, UpgradeReport};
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
            UpgradeMsg::Reset => {
                self.target = None;
                self.next_release = None;
                self.report = None;
                self.running = None;
                self.error.clear();
            }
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
            UpgradeMsg::Outdated => {
                let current = self
                    .report
                    .as_ref()
                    .is_some_and(|report| report.basis == Basis::Current);

                if current && self.running.is_none() {
                    self.running = Some(self.hub.check_upgrade(Basis::Current));
                }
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
    qproperty!("new_options", Read = new_options, Notify = state_changed);
    qproperty!(
        "new_options_state",
        Read = new_options_state,
        Notify = state_changed
    );
    qproperty!(
        "new_options_error",
        Read = new_options_error,
        Notify = state_changed
    );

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

    pub fn new_options(&self) -> Value {
        match self.report.as_ref().map(|report| &report.new_options) {
            Some(NewOptions::Found(found)) => found.iter().map(new_option).collect(),
            Some(NewOptions::NothingOlder | NewOptions::Failed(_)) | None => json!([]),
        }
    }

    pub fn new_options_state(&self) -> String {
        self.report
            .as_ref()
            .map_or("", |report| match report.new_options {
                NewOptions::Found(_) => "found",
                NewOptions::NothingOlder => "nothing-older",
                NewOptions::Failed(_) => "failed",
            })
            .to_owned()
    }

    pub fn new_options_error(&self) -> String {
        match self.report.as_ref().map(|report| &report.new_options) {
            Some(NewOptions::Failed(error)) => error.clone(),
            Some(NewOptions::Found(_) | NewOptions::NothingOlder) | None => String::new(),
        }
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

fn new_option(addition: &Addition) -> Value {
    let (reason, by) = match &addition.reason {
        Reason::InUse(module) => ("used", module),
        Reason::Installed(package) => ("installed", package),
        Reason::Related(module) => ("related", module),
    };

    json!({
        "option": addition.name.as_str(),
        "summary": addition.summary,
        "type": addition.type_name,
        "more": addition.more,
        "reason": reason,
        "by": by,
    })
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
