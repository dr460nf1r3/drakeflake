//! The binary caches of the host and of this machine, and what they have.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use drakeflake_caches::{
    CacheAddress, CacheError, CacheInfo, Cachix, CachixName, KNOWN, cachix, holds, info,
};
use drakeflake_closure::StoreName;
use drakeflake_exec::{Context, ExecError, LONG_TIMEOUT};
use drakeflake_flake::{FlakeError, LocalCaches, Nix, Placed, Target, host_caches, local_caches};
use drakeflake_render::OptionName;
use drakeflake_request::RequestError;

use super::editor::{self, Location};
use super::preview::is_this_machine;
use super::{Hub, InputsMsg, Mailboxes, NIX_STORE, Reply, Ticket};

pub const SUBSTITUTERS: &str = "nix.settings.substituters";
pub const KEYS: &str = "nix.settings.trusted-public-keys";

/// One request for each package and cache, so a long list would keep the servers busy.
const MAX_ASKED: usize = 100;
const HASH_LENGTH: usize = 32;

#[derive(Debug)]
pub enum CachesMsg {
    Read(Reply<Caches, ExecError>),
    Tested(CacheAddress, Reply<CacheInfo, CacheError>),
    Cachix(Reply<Cachix, CacheError>),
    /// The caches are those that were read for the question.
    Held(Reply<(Option<Caches>, Holders), CacheError>),
}

#[derive(Debug)]
pub struct Caches {
    pub host: Result<OfHost, FlakeError>,
    pub local: Result<LocalCaches, FlakeError>,
    /// The host is this machine, so a difference to it means something.
    pub is_here: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfHost {
    pub enabled: bool,
    pub substituters: Vec<(String, Vec<Location>)>,
    pub keys: Vec<(String, Vec<Location>)>,
}

/// What this machine has to build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    Paths(Vec<String>),
    Derivations(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Holders {
    /// By name and version of the package.
    pub found: BTreeMap<String, Vec<CacheAddress>>,
    pub asked: Vec<CacheAddress>,
    /// Caches that did not answer for every package.
    pub silent: Vec<CacheAddress>,
    /// Configured caches without an `https://` address, which only Nix itself can ask.
    pub unasked: Vec<String>,
    pub packages: usize,
    pub left_out: usize,
}

impl Caches {
    pub fn addresses(&self) -> impl Iterator<Item = &str> {
        let host = self.host.iter().flat_map(|host| &host.substituters);
        let local = self
            .local
            .iter()
            .flat_map(|local| &local.substituters.value);

        host.map(|(address, _)| address.as_str())
            .chain(local.map(String::as_str))
    }
}

pub fn load(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "caches",
        |job, target| {
            let caches = read(&job.hub, &job.nix, target);

            if job.token.is_cancelled() {
                Err(ExecError::Cancelled(None))
            } else {
                Ok(caches)
            }
        },
        |mail, reply| post(mail, CachesMsg::Read(reply)),
    )
}

pub fn test(hub: &Arc<Hub>, address: CacheAddress) -> Ticket {
    let asked = address.clone();

    hub.ask(
        "test-cache",
        move |job| info(job.nix.context(), &asked),
        |mail, reply| post(mail, CachesMsg::Tested(address, reply)),
    )
}

pub fn look_up(hub: &Arc<Hub>, name: CachixName) -> Ticket {
    hub.ask(
        "cachix",
        move |job| cachix(job.nix.context(), &name),
        |mail, reply| post(mail, CachesMsg::Cachix(reply)),
    )
}

/// `known` are the addresses the page shows. Without them the caches are read first.
pub fn who_has(hub: &Arc<Hub>, wanted: Wanted, known: Option<Vec<String>>) -> Ticket {
    hub.ask_about_target(
        "who-has",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("who-has", "Asking the binary caches…");

            let caches = known.is_none().then(|| read(&job.hub, &job.nix, target));

            let known = known.unwrap_or_else(|| {
                let addresses = caches.iter().flat_map(Caches::addresses);
                addresses.map(str::to_owned).collect()
            });

            let (asked, unasked) = addresses(&known);
            let exec = job.nix.context();
            let holders = holders(exec, &paths_of(exec, wanted)?, &asked)?;
            Ok((caches, Holders { unasked, ..holders }))
        },
        |mail, reply| post(mail, CachesMsg::Held(reply)),
    )
}

fn post(mail: &Mailboxes, message: CachesMsg) {
    mail.inputs.post(InputsMsg::Caches(message));
}

fn read(hub: &Hub, nix: &Nix, target: &Target) -> Caches {
    let _activity = hub
        .console()
        .activity("caches", "Reading the binary caches…");

    let dir = target.local_dir();
    let placed = |option: &str, entries: Vec<Placed>| {
        let option = OptionName::new(option);

        entries
            .into_iter()
            .map(|entry| {
                let mut places = editor::locate(&option, &entry.files, dir.as_deref());
                places.retain(|place| place.local);
                (entry.value, places)
            })
            .collect()
    };

    Caches {
        host: host_caches(nix, target).map(|host| OfHost {
            enabled: host.enabled,
            substituters: placed(SUBSTITUTERS, host.substituters),
            keys: placed(KEYS, host.keys),
        }),
        local: local_caches(nix),
        is_here: is_this_machine(nix, target),
    }
}

/// Without the settings behind it, such as `?priority=10`, since they do not make it another cache.
pub fn plain(address: &str) -> &str {
    address
        .split_once('?')
        .map_or(address, |(address, _)| address)
        .trim_end_matches('/')
}

/// The configured caches first, then the known ones. Apart from them the addresses that cannot be asked.
fn addresses(configured: &[String]) -> (Vec<CacheAddress>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let (mut asked, mut unasked) = (Vec::new(), Vec::new());

    for address in configured
        .iter()
        .map(|address| plain(address))
        .chain(KNOWN.iter().map(|known| known.address))
        .filter(|address| seen.insert(*address))
    {
        match address.parse() {
            Ok(address) => asked.push(address),
            Err(_) => unasked.push(address.to_owned()),
        }
    }

    (asked, unasked)
}

fn paths_of(exec: &Context, wanted: Wanted) -> Result<Vec<String>, CacheError> {
    let derivations = match wanted {
        Wanted::Paths(paths) => return Ok(paths),
        Wanted::Derivations(derivations) if derivations.is_empty() => return Ok(Vec::new()),
        Wanted::Derivations(derivations) => derivations,
    };

    let args = ["--query", "--outputs"]
        .into_iter()
        .chain(derivations.iter().map(String::as_str));

    let answer = exec
        .command("nix-store", args, LONG_TIMEOUT)
        .map_err(RequestError::Run)?;

    Ok(answer
        .stdout()
        .lines()
        .filter(|path| StoreName::of(path).output.is_empty())
        .map(str::to_owned)
        .collect())
}

fn holders(
    exec: &Context,
    paths: &[String],
    caches: &[CacheAddress],
) -> Result<Holders, CacheError> {
    let packages: Vec<(&str, String)> = paths
        .iter()
        .filter_map(|path| Some((hash_of(path)?, StoreName::of(path).label())))
        .collect();

    let asked: Vec<_> = packages.iter().take(MAX_ASKED).collect();
    let hashes: Vec<&str> = asked.iter().map(|(hash, _)| *hash).collect();

    let mut holders = Holders {
        packages: asked.len(),
        left_out: packages.len() - asked.len(),
        ..Holders::default()
    };

    if hashes.is_empty() {
        return Ok(holders);
    }

    for address in caches {
        match holds(exec, address, &hashes) {
            Ok(answers) => {
                holders.asked.push(address.clone());

                if answers.contains(&None) {
                    log::warn!("{} did not answer for every package", address.as_str());
                    holders.silent.push(address.clone());
                }

                for ((_, label), _) in asked
                    .iter()
                    .zip(answers)
                    .filter(|(_, has)| *has == Some(true))
                {
                    let known = holders.found.entry(label.clone()).or_default();
                    known.push(address.clone());
                }
            }
            Err(CacheError::Request(error)) if error.is_cancelled() => {
                return Err(CacheError::Request(error));
            }
            Err(error) => {
                log::warn!("{} was not asked: {error}", address.as_str());
                holders.silent.push(address.clone());
            }
        }
    }

    Ok(holders)
}

fn hash_of(path: &str) -> Option<&str> {
    let (hash, _) = path
        .strip_prefix(NIX_STORE)?
        .strip_prefix('/')?
        .split_once('-')?;

    let valid = hash.len() == HASH_LENGTH
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());

    valid.then_some(hash)
}

#[cfg(test)]
mod tests;
