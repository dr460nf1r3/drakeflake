use std::sync::Arc;

use drakeflake_checkup::{Finding, Kind, Reason, Remark, Useless};
use drakeflake_exec::CancelToken;
use serde_json::{Value, json};

use crate::hub::Hub;
use crate::hub::checkup::{Checkup, CheckupFailure};

/// Every program with a module can add to one list.
const SHOWN_FILES: usize = 3;

/// The search for settings without effect, which only runs on request.
#[derive(Default)]
pub struct UselessSearch {
    running: Option<CancelToken>,
    searched: bool,
    /// About the settings of the fix plan that stay.
    notes: Vec<String>,
}

impl UselessSearch {
    pub fn toggle(&mut self, hub: &Arc<Hub>) {
        if self.running.is_some() {
            self.cancel();
        } else {
            self.running = Some(hub.find_useless_settings());
        }
    }

    pub fn cancel(&self) {
        if let Some(token) = &self.running {
            token.cancel();
        }
    }

    /// The check that has just ended took the settings of an earlier search off the list.
    pub fn repeat(&mut self, hub: &Arc<Hub>) {
        if self.searched || self.running.is_some() {
            self.running = Some(hub.find_useless_settings());
        }
    }

    pub fn found(
        &mut self,
        result: Result<Vec<Finding>, CheckupFailure>,
        checkup: Option<&mut Checkup>,
    ) -> Result<(), CheckupFailure> {
        match result {
            Ok(findings) => {
                self.running = None;
                self.searched = true;

                if let Some(checkup) = checkup {
                    checkup
                        .findings
                        .retain(|finding| !matches!(finding.kind, Kind::Useless(_)));
                    checkup.findings.extend(findings);
                }

                Ok(())
            }
            Err(error) if error.is_cancelled() => {
                // An earlier search can end after the next one has started.
                self.running.take_if(|token| token.is_cancelled());
                Ok(())
            }
            Err(error) => {
                self.running = None;
                Err(error)
            }
        }
    }

    pub fn set_notes(&mut self, notes: Vec<String>) {
        self.notes = notes;
    }

    pub fn view(&self) -> Value {
        json!({
            "searching": self.running.is_some(),
            "searched": self.searched,
            "notes": self.notes,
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
