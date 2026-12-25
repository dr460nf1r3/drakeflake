use std::sync::Arc;

use drakeflake_checkup::{Finding, Kind, Reason, Remark, Useless};
use serde_json::{Value, json};

use crate::hub::checkup::{Checkup, CheckupFailure};
use crate::hub::{Hub, Reply, Request, checkup};

/// Every program with a module can add to one list.
const SHOWN_FILES: usize = 3;

/// The search for settings without effect, which only runs on request.
#[derive(Default)]
pub struct UselessSearch {
    request: Request,
    searched: bool,
}

impl UselessSearch {
    pub fn toggle(&mut self, hub: &Arc<Hub>) {
        if self.request.is_running() {
            self.cancel();
        } else {
            self.request.ask((), checkup::useless::find(hub));
        }
    }

    pub fn cancel(&mut self) {
        self.request.cancel();
    }

    pub fn error(&self) -> String {
        self.request.error()
    }

    pub fn clear_error(&mut self) {
        self.request.clear_error();
    }

    /// The check that has just ended took the settings of an earlier search off the list.
    pub fn repeat(&mut self, hub: &Arc<Hub>) {
        if self.searched || self.request.is_running() {
            self.request.ask((), checkup::useless::find(hub));
        }
    }

    pub fn found(
        &mut self,
        reply: Reply<Vec<Finding>, CheckupFailure>,
        checkup: Option<&mut Checkup>,
    ) {
        let Some(findings) = self.request.answer(reply) else {
            return;
        };

        self.searched = true;

        if let Some(checkup) = checkup {
            checkup
                .findings
                .retain(|finding| !matches!(finding.kind, Kind::Useless(_)));
            checkup.findings.extend(findings);
        }
    }

    #[cfg(test)]
    pub fn pretend(&mut self, found: Vec<Finding>) -> Reply<Vec<Finding>, CheckupFailure> {
        self.request.pretend((), Ok(found))
    }

    /// `notes` are about the settings of the fix plan that stay.
    pub fn view(&self, notes: &[String]) -> Value {
        json!({
            "searching": self.request.is_running(),
            "searched": self.searched,
            "notes": notes,
        })
    }
}

pub fn details(useless: &Useless) -> Value {
    let (reason, files) = match &useless.reason {
        Reason::Default => ("default", String::new()),
        Reason::SetTwice(files) => ("twice", listed(files)),
        Reason::Overridden(files) => ("overridden", listed(files)),
    };

    let comment = match useless.remark {
        Some(Remark::Goes) => "goes",
        Some(Remark::Stays) => "stays",
        None => "",
    };

    json!({
        "reason": reason,
        "files": files,
        "comment": comment,
        "refusal": useless.refusal.as_deref().unwrap_or_default(),
    })
}

fn listed(files: &[String]) -> String {
    let mut names: Vec<&str> = files.iter().map(String::as_str).take(SHOWN_FILES).collect();

    if files.len() > SHOWN_FILES {
        names.push("…");
    }

    names.join(", ")
}
