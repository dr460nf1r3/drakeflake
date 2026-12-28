mod rows;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_vulnix::{PackageCve, Report};
use qtbridge::qobject;
use serde_json::Value;

use crate::hub::vulnerabilities::{Scan, ShownOn};
use crate::hub::{Hub, Request, VulnerabilitiesMsg, vulnerabilities};
use crate::models::vec_model::hub_model;

#[derive(Default)]
pub struct VulnerabilityModel {
    hub: Arc<Hub>,
    report: Option<Report>,
    system: Option<PathBuf>,
    hidden: BTreeSet<PackageCve>,
    request: Request,
}

hub_model!(VulnerabilityModel);
hub_model!(VulnerabilityModel, vulnerabilities, state_changed);

impl VulnerabilityModel {
    fn handle(&mut self, message: VulnerabilitiesMsg) {
        match message {
            VulnerabilitiesMsg::Shown { report, system } => {
                self.report = report;
                self.system = system;
            }
            // A home has another report than the whole system. A scan goes on, since it takes minutes.
            VulnerabilitiesMsg::Reset => {
                self.request.clear_error();
                self.report = None;
                self.system = None;
            }
            VulnerabilitiesMsg::Scanned(reply) => {
                if let Some(Scan { kind, report }) = self.request.answer(reply)
                    && kind == self.hub.capabilities().kind
                {
                    self.system = Some(report.system.clone());
                    self.report = Some(report);
                }
            }
            VulnerabilitiesMsg::Hidden(Ok(hidden)) => self.hidden = hidden,
            VulnerabilitiesMsg::Hidden(Err(error)) => self.request.fail((), &error),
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
        self.request.is_running()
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
        self.request.error()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn load(&self) {
        vulnerabilities::load(&self.hub, ShownOn::Page);
    }

    /// Reads the last report for the Overview, which leaves new findings to the tray.
    #[qslot]
    pub fn load_summary(&self) {
        vulnerabilities::load(&self.hub, ShownOn::Overview);
    }

    #[qslot]
    pub fn scan(&mut self) {
        if !self.request.is_running() {
            self.request.ask((), vulnerabilities::scan(&self.hub));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cancel(&mut self) {
        self.request.cancel();
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.request.clear_error();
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
        vulnerabilities::set_hidden(&self.hub, PackageCve { package, cve }, hide);
    }
}

#[cfg(test)]
mod tests;
