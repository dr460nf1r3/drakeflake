use std::collections::BTreeMap;
use std::path::PathBuf;

use drakeflake_exec::Context;

use crate::error::UnitsError;
use crate::manager::{Action, Manager};
use crate::name::UnitName;

const PROPERTIES: &str = "--property=LoadState,ActiveState,SubState,Result,NRestarts,\
    FragmentPath,CanStart,CanStop,CanReload,RefuseManualStart,RefuseManualStop";

/// What systemd knows about one unit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    pub load: String,
    pub active: String,
    pub sub: String,
    /// How the unit ended, such as `exit-code`.
    pub result: String,
    pub restarts: u32,
    /// `None` for a unit without a file.
    pub fragment: Option<PathBuf>,
    pub can_start: bool,
    pub can_stop: bool,
    pub can_reload: bool,
}

impl Shown {
    /// Whether the action makes sense now and the unit takes it from a user.
    #[must_use = "only reads the unit"]
    pub fn allows(&self, action: Action) -> bool {
        let is_stopped = matches!(self.active.as_str(), "inactive" | "");
        let has_failed = self.active == "failed";

        match action {
            Action::Start => self.can_start && is_stopped,
            Action::Stop => self.can_stop && !is_stopped && !has_failed,
            Action::Restart => self.can_start && !is_stopped && (self.can_stop || has_failed),
            Action::Reload => self.can_reload && self.active == "active",
        }
    }

    fn parse(output: &str) -> Self {
        let found = properties(output);
        let text = |key: &str| found.get(key).copied().unwrap_or_default();
        let is = |key: &str| text(key) == "yes";

        Self {
            load: text("LoadState").to_owned(),
            active: text("ActiveState").to_owned(),
            sub: text("SubState").to_owned(),
            result: text("Result").to_owned(),
            restarts: text("NRestarts").parse().unwrap_or_default(),
            fragment: Some(text("FragmentPath"))
                .filter(|path| !path.is_empty())
                .map(PathBuf::from),
            can_start: is("CanStart") && !is("RefuseManualStart"),
            can_stop: is("CanStop") && !is("RefuseManualStop"),
            can_reload: is("CanReload"),
        }
    }
}

/// A unit that does not exist has `not-found` as its load state.
pub fn show(exec: &Context, manager: Manager, unit: &UnitName) -> Result<Shown, UnitsError> {
    let answer = manager.ask(exec, ["show", PROPERTIES, "--", unit.as_str()])?;

    Ok(Shown::parse(answer.stdout()))
}

pub fn properties(block: &str) -> BTreeMap<&str, &str> {
    block
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect()
}

#[cfg(test)]
mod tests;
