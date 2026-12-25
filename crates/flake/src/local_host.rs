//! Which configuration of a flake belongs to this machine and user.

use core::time::Duration;
use std::path::Path;

use drakeflake_exec::Context;
#[cfg(target_os = "macos")]
use drakeflake_exec::SHORT_TIMEOUT;

use crate::error::FlakeError;
use crate::flake_target::SystemKind;
use crate::hosts::Host;

/// It asks the name server, which may never answer. The short names are enough for most homes.
const FULL_NAME_TIMEOUT: Duration = Duration::from_secs(1);

/// What a choice without a name goes by.
#[derive(Debug, Default)]
struct Here {
    host: Option<String>,
    homes: Vec<String>,
    /// Without a system made by Nix, the only declared one belongs to another machine.
    nix_system: bool,
}

/// Asks for the full name of the machine only when the flake has homes.
/// Without a `kind`, the first configuration with the `preferred` name wins.
pub fn find_host(
    context: &Context,
    hosts: &[Host],
    preferred: Option<&str>,
    kind: Option<SystemKind>,
) -> Result<Host, FlakeError> {
    if let (Some(name), Some(kind)) = (preferred.filter(|name| !name.is_empty()), kind) {
        return declared_as(hosts, name, kind);
    }

    let homes = hosts.iter().any(|host| host.kind == SystemKind::Home)
        && preferred.is_none_or(str::is_empty);

    let host = local_hostname(context);
    let here = Here {
        homes: if homes {
            local_home_names(context, host.as_deref())
        } else {
            Vec::new()
        },
        nix_system: Path::new("/run/current-system").exists(),
        host,
    };

    choose(hosts, preferred, &here)
}

fn declared_as(hosts: &[Host], name: &str, kind: SystemKind) -> Result<Host, FlakeError> {
    let found = hosts
        .iter()
        .find(|host| host.name == name && host.kind == kind);

    found.cloned().ok_or_else(|| {
        let names: Vec<String> = hosts
            .iter()
            .map(|host| format!("{}.{}", host.kind.attr(), host.name))
            .collect();

        FlakeError::HostNotDeclared {
            host: format!("{}.{name}", kind.attr()).into(),
            found: names.join(", "),
        }
    })
}

fn choose(hosts: &[Host], preferred: Option<&str>, here: &Here) -> Result<Host, FlakeError> {
    let local = here.host.as_deref();

    let (homes, systems): (Vec<Host>, Vec<Host>) = hosts
        .iter()
        .cloned()
        .partition(|host| host.kind == SystemKind::Home);

    if homes.is_empty() || preferred.is_some_and(|name| !name.is_empty()) {
        return choose_host(hosts, preferred, local);
    }

    let is_local = |host: &Host| local.is_some_and(|name| host.name == name);

    if (here.nix_system || systems.iter().any(is_local))
        && let Ok(system) = choose_host(&systems, None, local)
    {
        return Ok(system);
    }

    let own = here
        .homes
        .iter()
        .find_map(|name| homes.iter().find(|home| home.name == name.as_str()));

    own.map_or_else(|| choose_host(hosts, None, None), |home| Ok(home.clone()))
}

/// The names Home Manager looks for when none is given, in its order.
#[must_use = "only reads the names"]
pub fn local_home_names(context: &Context, host: Option<&str>) -> Vec<String> {
    let full = context
        .probe("hostname", ["-f"], FULL_NAME_TIMEOUT)
        .ok()
        .filter(|captured| captured.success() && captured.raw_stdout().is_none())
        .map(|captured| captured.stdout().trim().to_owned());

    std::env::var("USER")
        .ok()
        .filter(|user| !user.is_empty())
        .map(|user| home_names(&user, full.as_deref(), host))
        .unwrap_or_default()
}

fn home_names(user: &str, full: Option<&str>, host: Option<&str>) -> Vec<String> {
    let short = host.and_then(|host| host.split('.').next());

    let mut names: Vec<String> = [full, host, short]
        .into_iter()
        .flatten()
        .filter(|name| !name.is_empty())
        .map(|name| format!("{user}@{name}"))
        .collect();

    names.push(user.to_owned());
    names.dedup();
    names
}

#[must_use = "only reads the host name"]
pub fn local_hostname(context: &Context) -> Option<String> {
    let clean = |text: String| Some(text.trim().to_owned()).filter(|host| !host.is_empty());

    std::fs::read_to_string("/etc/hostname")
        .ok()
        .and_then(clean)
        .or_else(|| std::env::var("HOSTNAME").ok().and_then(clean))
        .or_else(|| macos_hostname(context).and_then(clean))
}

pub fn choose_host(
    hosts: &[Host],
    preferred: Option<&str>,
    local: Option<&str>,
) -> Result<Host, FlakeError> {
    let declared = |name: &str| hosts.iter().find(|host| host.name == name).cloned();

    if let Some(wanted) = preferred.filter(|name| !name.is_empty()) {
        return declared(wanted).ok_or_else(|| FlakeError::HostNotDeclared {
            host: wanted.into(),
            found: host_names(hosts),
        });
    }

    if let Some(local) = local.and_then(declared) {
        log::debug!(
            "no host configured. Using this machine's host {}",
            local.name
        );
        return Ok(local);
    }

    match hosts {
        [] => Err(FlakeError::NoHostsDeclared),
        [only] => {
            log::debug!(
                "no host configured. Using the only declared host {}",
                only.name
            );
            Ok(only.clone())
        }
        _ => Err(FlakeError::SeveralHosts(host_names(hosts))),
    }
}

fn host_names(hosts: &[Host]) -> String {
    hosts
        .iter()
        .map(|host| host.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// macOS has neither `/etc/hostname` nor `HOSTNAME` set by default.
#[cfg(target_os = "macos")]
fn macos_hostname(context: &Context) -> Option<String> {
    context
        .probe("scutil", ["--get", "LocalHostName"], SHORT_TIMEOUT)
        .ok()
        .filter(|captured| captured.success() && captured.raw_stdout().is_none())
        .map(drakeflake_exec::Captured::into_stdout)
}

#[cfg(not(target_os = "macos"))]
const fn macos_hostname(_context: &Context) -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
