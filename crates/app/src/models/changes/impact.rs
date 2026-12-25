//! The last **Check Impact** and whether it still fits the staged changes.

use std::path::PathBuf;

use drakeflake_state::ManagedState;
use drakeflake_validate::display_value;
use serde_json::{Value, json};

use super::ChangeModel;
use crate::hub::impact::{Ending, ImpactMsg, Report, SettingChange, Step, saves_first};
use crate::hub::{Outcome, impact};
use crate::models::impact::impact_json;
use crate::models::one_line;

const VALUE_LENGTH: usize = 300;

#[derive(Debug, Default)]
pub struct Check {
    /// The selected host is this machine.
    here: bool,
    state: State,
    plan: ManagedState,
    /// The flake or the running system changed since.
    outdated: bool,
    /// What ran when the check ended. `None` until its operation is over.
    running: Option<PathBuf>,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    None,
    Running(Step),
    Ended(Ending),
}

impl Check {
    pub fn handle(&mut self, message: ImpactMsg) {
        let running = matches!(self.state, State::Running(_));

        match message {
            ImpactMsg::Here(here) => self.here = here,
            ImpactMsg::At(_) | ImpactMsg::Ended(_) if !running => {
                log::debug!("dropping the impact on another host");
            }
            ImpactMsg::At(step) => self.state = State::Running(step),
            ImpactMsg::Ended(Ending::Stopped(Outcome::Cancelled)) => self.state = State::None,
            ImpactMsg::Ended(ending) => self.state = State::Ended(ending),
            ImpactMsg::Runs(now) => {
                if self.running.is_some() && self.running != now {
                    self.outdate();
                }

                self.running = now;
            }
        }
    }

    /// A check that saves the changes first is made for just that save.
    pub const fn outdate(&mut self) {
        self.outdated = !matches!(self.state, State::Running(_));
    }

    pub fn forget(&mut self) {
        self.state = State::None;
        self.here = false;
    }

    fn start(&mut self, plan: ManagedState) {
        self.state = State::Running(Step::Evaluate);
        self.plan = plan;
        self.outdated = false;
        self.running = None;
    }

    fn json(&self, plan: &ManagedState, staged: bool) -> Value {
        let (state, step, report) = match &self.state {
            State::None => ("none", "", Value::Null),
            State::Running(Step::Evaluate) => ("running", "evaluate", Value::Null),
            State::Running(Step::Build) => ("running", "build", Value::Null),
            State::Running(Step::Compare) => ("running", "compare", Value::Null),
            State::Ended(Ending::Compared(report)) => ("compared", "", report_json(report)),
            State::Ended(Ending::NoRoom(space)) => (
                "no-room",
                "",
                json!({ "need": space.need, "free": space.free }),
            ),
            State::Ended(Ending::Stopped(_)) => ("failed", "", Value::Null),
        };

        json!({
            "available": self.here,
            "saves_first": staged && saves_first(plan),
            "state": state,
            "step": step,
            "old": self.outdated || self.plan != *plan,
            "report": report,
        })
    }
}

impl ChangeModel {
    pub(super) fn start_impact(&mut self) -> String {
        let plan = self.plan();

        match impact::start(&self.hub, plan.clone()) {
            Ok(()) => {
                self.impact.start(plan);
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn impact_value(&self) -> Value {
        self.impact.json(&self.plan(), !self.rows.is_empty())
    }
}

fn report_json(report: &Report) -> Value {
    json!({
        "impact": impact_json(&report.impact),
        "settings": report.settings.iter().map(setting_json).collect::<Vec<_>>(),
    })
}

fn setting_json(setting: &SettingChange) -> Value {
    let shown = |value: &Option<Value>| {
        value
            .as_ref()
            .map(|value| one_line(&display_value(value), VALUE_LENGTH))
    };

    json!({
        "name": setting.name.as_str(),
        "before": shown(&setting.before),
        "after": shown(&setting.after),
        "same": setting.before.is_some() && setting.before == setting.after,
    })
}

#[cfg(test)]
pub mod tests;
