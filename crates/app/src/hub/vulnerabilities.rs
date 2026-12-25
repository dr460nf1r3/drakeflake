//! Known vulnerabilities of the running system, for the Vulnerabilities page.

use core::fmt;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_flake::SystemKind;
use drakeflake_vulnix::{PackageCve, Report, Store, VulnixError};

use super::fleet::now;
use super::job::Job;
use super::try_package::{ToolError, find_or_build};
use super::{Hub, Reply, Ticket, generations};

#[derive(Debug)]
pub enum VulnerabilitiesMsg {
    /// Another flake or host is loading.
    Reset,
    Shown {
        report: Option<Report>,
        /// The store path of the system that runs now.
        system: Option<PathBuf>,
    },
    Scanned(Reply<Report, ScanError>),
    Hidden(Result<BTreeSet<PackageCve>, VulnixError>),
}

#[derive(Debug)]
pub enum ScanError {
    Tool(ToolError),
    Vulnix(VulnixError),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tool(error) => error.fmt(f),
            Self::Vulnix(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ScanError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Tool(error) => Some(error),
            Self::Vulnix(error) => Some(error),
        }
    }
}

pub fn load(hub: &Arc<Hub>) {
    hub.spawn_background("vulnerabilities", |hub, _| {
        let mail = &hub.mail.vulnerabilities;
        let kind = hub.capabilities().kind;
        let store = store_of(kind);

        let report = store.as_ref().ok().and_then(Store::report);

        if let (Ok(store), Some(report)) = (&store, &report) {
            mark_seen(store, report);
        }

        mail.post(VulnerabilitiesMsg::Shown {
            report,
            system: generations::running(kind),
        });
        mail.post(VulnerabilitiesMsg::Hidden(
            store.and_then(|store| store.hidden()),
        ));
    });
}

/// The system that runs is scanned, so a reload of the flake changes nothing about it.
pub fn scan(hub: &Arc<Hub>) -> Ticket {
    hub.ask("vulnix", report, |mail, reply| {
        mail.vulnerabilities
            .post(VulnerabilitiesMsg::Scanned(reply));
    })
}

fn report(job: &Job) -> Result<Report, ScanError> {
    let (hub, nix) = (&job.hub, &job.nix);
    let kind = hub.capabilities().kind;
    let system = generations::running(kind).ok_or(ScanError::Vulnix(VulnixError::NoSystem))?;
    let store = store_of(kind).map_err(ScanError::Vulnix)?;
    let activity = hub.console().activity("vulnix", "Getting vulnix…");
    let vulnix = find_or_build(nix, job.target.as_ref(), "vulnix").map_err(ScanError::Tool)?;

    activity.update("Looking for known vulnerabilities…");

    let report = drakeflake_vulnix::scan(nix.context(), &vulnix, system, &store.data(), now())
        .map_err(ScanError::Vulnix)?;

    if let Err(error) = store.save_report(&report) {
        log::warn!("the vulnerability report is not kept: {error}");
    }

    mark_seen(&store, &report);

    Ok(report)
}

fn store_of(kind: SystemKind) -> Result<Store, VulnixError> {
    match kind {
        SystemKind::NixOs | SystemKind::Darwin => Store::user(),
        SystemKind::Home => Store::home(),
    }
}

/// The tray reports only what the page did not show yet.
fn mark_seen(store: &Store, report: &Report) {
    if let Err(error) = store.mark_seen(report) {
        log::warn!("the tray may report known vulnerabilities: {error}");
    }
}

pub fn set_hidden(hub: &Arc<Hub>, entry: PackageCve, hide: bool) {
    hub.spawn_background("hide-vulnerability", move |hub, _| {
        let result = Store::user().and_then(|store| {
            store.edit_hidden(|all| {
                if hide {
                    all.insert(entry);
                } else {
                    all.remove(&entry);
                }
            })
        });

        hub.mail
            .vulnerabilities
            .post(VulnerabilitiesMsg::Hidden(result));
    });
}

#[cfg(test)]
mod tests;
