mod rows;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_vulnix::{PackageCve, Report};
use qtbridge::qobject;
use serde_json::Value;

use crate::hub::{Hub, VulnerabilitiesMsg};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct VulnerabilityModel {
    hub: Arc<Hub>,
    report: Option<Report>,
    system: Option<PathBuf>,
    hidden: BTreeSet<PackageCve>,
    running: Option<CancelToken>,
    error: String,
}

impl VulnerabilityModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: VulnerabilitiesMsg) {
        match message {
            VulnerabilitiesMsg::Shown { report, system } => {
                self.report = report;
                self.system = system;
            }
            VulnerabilitiesMsg::Scanned(result) => {
                self.running = None;

                match result {
                    Ok(report) => {
                        self.system = Some(report.system.clone());
                        self.report = Some(report);
                    }
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.error = error.to_string(),
                }
            }
            VulnerabilitiesMsg::Hidden(Ok(hidden)) => self.hidden = hidden,
            VulnerabilitiesMsg::Hidden(Err(error)) => self.error = error.to_string(),
        }
    }
}

#[qobject]
impl VulnerabilityModel {
    qproperty!("scanning", Read = scanning, Notify = state_changed);
    qproperty!("scanned_at", Read = scanned_at, Notify = state_changed);
    qproperty!("outdated", Read = outdated, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);

    pub const fn scanning(&self) -> bool {
        self.running.is_some()
    }

    pub fn scanned_at(&self) -> i64 {
        self.report.as_ref().map_or(0, |report| report.scanned_at)
    }

    pub fn outdated(&self) -> bool {
        self.report
            .as_ref()
            .is_some_and(|report| Some(&report.system) != self.system.as_ref())
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().vulnerabilities.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&self) {
        self.hub.load_vulnerabilities();
    }

    #[qslot]
    pub fn scan(&mut self) {
        if self.running.is_none() {
            self.error.clear();
            self.running = Some(self.hub.scan_vulnerabilities());
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cancel(&self) {
        if let Some(token) = &self.running {
            token.cancel();
        }
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.error.clear();
        self.state_changed();
    }

    #[qslot]
    pub fn search(&self, query: String, only_high: bool, with_hidden: bool) -> Value {
        let packages = self
            .report
            .as_ref()
            .map_or(&[][..], |report| &report.packages);

        rows::search(
            packages,
            &self.hidden,
            &rows::Filter {
                query: &query.to_lowercase(),
                only_high,
                with_hidden,
            },
        )
    }

    #[qslot]
    pub fn set_hidden(&self, package: String, cve: String, hide: bool) {
        self.hub
            .hide_vulnerability(PackageCve { package, cve }, hide);
    }
}
