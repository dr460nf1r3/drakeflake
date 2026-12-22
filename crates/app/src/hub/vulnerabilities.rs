//! Known vulnerabilities of the running system, for the Vulnerabilities page.

use core::fmt;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::{CancelToken, ExecError};
use drakeflake_flake::Nix;
use drakeflake_vulnix::{Hidden, Report, Store, VulnixError, running_system};

use super::fleet::now;
use super::try_package::{BuildError, build_tool};
use super::{Hub, find_program};

#[derive(Debug)]
pub enum VulnerabilitiesMsg {
    Shown {
        report: Option<Report>,
        /// The store path of the system that runs now.
        system: Option<PathBuf>,
    },
    Scanned(Result<Report, ScanError>),
    Hidden(Result<BTreeSet<Hidden>, VulnixError>),
}

#[derive(Debug)]
pub enum ScanError {
    NoTarget,
    NoVulnix,
    Build(BuildError),
    Vulnix(VulnixError),
}

impl ScanError {
    pub const fn is_cancelled(&self) -> bool {
        matches!(
            self,
            Self::Vulnix(VulnixError::Run(ExecError::Cancelled(_)))
        )
    }
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTarget => {
                f.write_str("vulnix is not installed, and no flake is loaded to get it from.")
            }
            Self::NoVulnix => f.write_str("The package vulnix has no program of that name."),
            Self::Build(error) => write!(f, "Cannot get vulnix: {error}"),
            Self::Vulnix(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ScanError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoTarget | Self::NoVulnix => None,
            Self::Build(error) => Some(error),
            Self::Vulnix(error) => Some(error),
        }
    }
}

pub fn load(hub: &Arc<Hub>) {
    hub.spawn_background("vulnerabilities", |hub, _| {
        let mail = &hub.mail.vulnerabilities;
        let store = Store::user();

        mail.post(VulnerabilitiesMsg::Shown {
            report: store.as_ref().ok().and_then(Store::report),
            system: running_system(),
        });
        mail.post(VulnerabilitiesMsg::Hidden(
            store.and_then(|store| store.hidden()),
        ));
    });
}

pub fn scan(hub: &Arc<Hub>) -> CancelToken {
    hub.spawn_cancellable("vulnix", |hub, nix| {
        let result =
            report(hub, nix).inspect_err(|error| log::warn!("no vulnerability report: {error}"));

        hub.mail
            .vulnerabilities
            .post(VulnerabilitiesMsg::Scanned(result));
    })
}

fn report(hub: &Hub, nix: &Nix) -> Result<Report, ScanError> {
    let system = running_system().ok_or(ScanError::Vulnix(VulnixError::NoSystem))?;
    let store = Store::user().map_err(ScanError::Vulnix)?;
    let activity = hub.console().activity("vulnix", "Getting vulnix…");
    let vulnix = program(hub, nix)?;

    activity.update("Looking for known vulnerabilities…");

    let report = drakeflake_vulnix::scan(nix.context(), &vulnix, system, &store.data(), now())
        .map_err(ScanError::Vulnix)?;

    if let Err(error) = store.save_report(&report) {
        log::warn!("the vulnerability report is not kept: {error}");
    }

    Ok(report)
}

fn program(hub: &Hub, nix: &Nix) -> Result<PathBuf, ScanError> {
    if let Some(found) = find_program("vulnix") {
        return Ok(found);
    }

    let target = hub.target().ok_or(ScanError::NoTarget)?;

    build_tool(nix, &target, "vulnix")
        .map_err(ScanError::Build)?
        .into_iter()
        .map(|path| path.join("bin/vulnix"))
        .find(|path| path.is_file())
        .ok_or(ScanError::NoVulnix)
}

pub fn set_hidden(hub: &Arc<Hub>, entry: Hidden, hide: bool) {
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
