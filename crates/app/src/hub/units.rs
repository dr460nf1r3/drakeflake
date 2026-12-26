//! The systemd units of this machine, for the Services page. The text of a log goes to the page and
//! nowhere else, since programs print secrets there.

mod after_switch;
mod definitions;
mod origin;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::sync::Arc;

pub use definitions::{Definition, Definitions, define};
use drakeflake_flake::{FlakeError, SystemKind};
use drakeflake_units::{
    Action, Cursor, Journal, Manager, Shown, Unit, UnitName, UnitsError, Which, action_args,
    installed, journal, show,
};
#[cfg(test)]
pub use origin::Setting;
pub use origin::{Origin, find_origin};

use super::argv::arg;
use super::impact::is_here;
use super::job::Job;
use super::operations::Exclusive;
use super::{Hub, HubError, Operation, Reply, Ticket, find_program, find_root_program};

const POLKIT: &str = "polkit.service";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnitKey {
    pub manager: Manager,
    pub name: UnitName,
}

#[derive(Debug)]
pub enum UnitsMsg {
    /// Another flake or host is loading.
    Reset,
    Listed(Reply<Listing, UnitsError>),
    Defined(Reply<Definitions, FlakeError>),
    Watched(Reply<Watched, UnitsError>),
    Origin(Reply<Origin, FlakeError>),
    /// What fails since the last switch and did not before.
    NewFailures(Vec<UnitKey>),
}

#[derive(Debug)]
pub struct Listing {
    /// Another host has units and no state here.
    pub here: bool,
    pub units: Vec<(Manager, Unit)>,
    /// The units with a file, which takes longer to read and rarely changes.
    pub installed: Option<Vec<UnitKey>>,
}

/// What the page asks about the open unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogUse {
    Skip,
    Read,
}

#[derive(Debug)]
pub struct Watched {
    pub shown: Shown,
    pub log: Option<Result<Journal, UnitsError>>,
}

pub fn list(hub: &Arc<Hub>) -> Ticket {
    hub.ask(
        "units",
        |job| {
            let managers = managers(job);

            if !shows_state(job) {
                return Ok(Listing {
                    here: false,
                    units: Vec::new(),
                    installed: None,
                });
            }

            let exec = job.nix.context();
            let units = from_each(managers, |manager| {
                drakeflake_units::list(exec, manager, Which::All)
            })?;

            let files = from_each(managers, |manager| installed(exec, manager))?;

            Ok(Listing {
                here: true,
                units,
                installed: Some(
                    files
                        .into_iter()
                        .map(|(manager, name)| UnitKey { manager, name })
                        .collect(),
                ),
            })
        },
        |mail, reply| mail.units.post(UnitsMsg::Listed(reply)),
    )
}

/// Only the state, for a page that already knows that the units are those of this machine.
pub fn list_again(hub: &Arc<Hub>) -> Ticket {
    hub.ask(
        "units",
        |job| {
            let units = from_each(managers(job), |manager| {
                drakeflake_units::list(job.nix.context(), manager, Which::All)
            })?;

            Ok(Listing {
                here: true,
                units,
                installed: None,
            })
        },
        |mail, reply| mail.units.post(UnitsMsg::Listed(reply)),
    )
}

/// The log goes on after `cursor`.
pub fn watch(hub: &Arc<Hub>, key: UnitKey, log: LogUse, cursor: Option<Cursor>) -> Ticket {
    hub.ask(
        "unit",
        move |job| {
            let exec = job.nix.context();

            Ok(Watched {
                shown: show(exec, key.manager, &key.name)?,
                log: (log == LogUse::Read)
                    .then(|| journal(exec, key.manager, &key.name, cursor.as_ref())),
            })
        },
        |mail, reply| mail.units.post(UnitsMsg::Watched(reply)),
    )
}

/// systemd asks polkit itself, so the root helper has no part in this.
pub fn act(hub: &Arc<Hub>, key: &UnitKey, action: Action) -> Result<(), HubError> {
    let key = key.clone();

    hub.spawn_exclusive(Operation::Unit, move |run| {
        let command = command(run, &key, action);
        run.in_work_dir(|dir| run.stream_command(&command, dir))
    })
}

fn command(run: &Exclusive, key: &UnitKey, action: Action) -> Vec<OsString> {
    let args = action_args(key.manager, action, &key.name);
    let args = args.into_iter().map(arg);

    if key.manager == Manager::System
        && !polkit_answers(run)
        && let Some(sudo) = find_program("sudo")
        && let Ok(systemctl) = find_root_program("systemctl")
    {
        return [arg(sudo), arg(systemctl)]
            .into_iter()
            .chain(args)
            .collect();
    }

    core::iter::once(arg("systemctl")).chain(args).collect()
}

fn polkit_answers(run: &Exclusive) -> bool {
    let Ok(polkit) = POLKIT.parse() else {
        return true;
    };

    show(run.nix().context(), Manager::System, &polkit).map_or(true, |found| found.load == "loaded")
}

fn managers(job: &Job) -> &'static [Manager] {
    match job.hub.capabilities().kind {
        SystemKind::NixOs => &[Manager::System, Manager::User],
        SystemKind::Darwin | SystemKind::Home => &[Manager::User],
    }
}

fn shows_state(job: &Job) -> bool {
    job.target.as_ref().is_none_or(|target| match target.kind {
        SystemKind::Home => job.hub.capabilities().native,
        SystemKind::NixOs | SystemKind::Darwin => is_here(&job.nix, target),
    })
}

fn from_each<T>(
    managers: &[Manager],
    read: impl Fn(Manager) -> Result<Vec<T>, UnitsError>,
) -> Result<Vec<(Manager, T)>, UnitsError> {
    let mut all = Vec::new();

    for &manager in managers {
        match read(manager) {
            Ok(found) => all.extend(found.into_iter().map(|unit| (manager, unit))),
            // Without a login session the user has no systemd of their own.
            Err(error) if manager == Manager::User && managers.len() > 1 => {
                log::debug!("no units of the user: {error}");
            }
            Err(error) => return Err(error),
        }
    }

    Ok(all)
}
