//! Inputs of this machine and its network are refused, since a flake can read every input it names.

use core::fmt;
use core::net::{Ipv4Addr, Ipv6Addr};
use std::collections::BTreeMap;
use std::path::{Component, Path};

use serde::Deserialize;
use serde_json::Value;

use super::FlakeReference;

const LOCAL_NAMES: [&str; 6] = [
    "localhost",
    "localdomain",
    "local",
    "lan",
    "internal",
    "home.arpa",
];

/// Something a flake from the network must not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Misplaced {
    /// `None` when it is the flake itself, for example after a redirect.
    input: Option<String>,
    address: String,
}

/// Where the flake was found.
#[derive(Debug, Clone, Copy)]
pub(super) struct Home<'a> {
    pub reference: &'a FlakeReference,
    /// The copy of the flake in the store.
    pub store_path: Option<&'a Path>,
}

#[derive(Deserialize)]
struct Lock {
    nodes: BTreeMap<String, Node>,
    root: String,
}

#[derive(Deserialize)]
struct Node {
    #[serde(default)]
    locked: Value,
    #[serde(default)]
    parent: Option<Vec<String>>,
}

impl Home<'_> {
    /// Checks the flake and its inputs at any depth. Everything that is not known to be harmless is refused.
    pub fn check(self, flake: &Value, locks: &Value) -> Result<(), Misplaced> {
        if !self.is_remote(flake) {
            return Err(Misplaced {
                input: None,
                address: describe(flake),
            });
        }

        let lock = Lock::deserialize(locks).map_err(|_error| Misplaced {
            input: None,
            address: "without a readable flake.lock".to_owned(),
        })?;

        let misplaced = lock.nodes.into_iter().find(|(name, node)| {
            *name != lock.root && !self.is_remote(&node.locked) && !self.is_inside(node)
        });

        misplaced.map_or(Ok(()), |(name, node)| {
            Err(Misplaced {
                input: Some(name),
                address: describe(&node.locked),
            })
        })
    }

    fn is_remote(self, locked: &Value) -> bool {
        match text(locked, "type") {
            Some("github" | "gitlab" | "sourcehut") => locked
                .get("host")
                .is_none_or(|host| host.as_str().is_some_and(|host| self.is_allowed(host))),
            Some("git" | "hg" | "tarball" | "file") => text(locked, "url")
                .and_then(web_authority)
                .is_some_and(|authority| self.is_allowed(authority)),
            _ => false,
        }
    }

    /// Nix itself keeps a relative path inside of the flake that names it. Lix writes the whole path instead.
    fn is_inside(self, node: &Node) -> bool {
        if text(&node.locked, "type") != Some("path") {
            return false;
        }

        let Some(path) = text(&node.locked, "path").map(Path::new) else {
            return false;
        };

        if path.is_relative() {
            return node.parent.is_some();
        }

        self.store_path.is_some_and(|store| {
            path.starts_with(store) && !path.components().any(|part| part == Component::ParentDir)
        })
    }

    fn is_allowed(self, authority: &str) -> bool {
        let host = host_of(authority);

        !is_local(&host)
            || web_authority(self.reference.as_str()).is_some_and(|own| host_of(own) == host)
    }
}

impl fmt::Display for Misplaced {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let address = self.address.escape_debug();

        match &self.input {
            Some(input) => write!(
                f,
                "The flake was not evaluated. Its input \"{}\" is {address}.",
                input.escape_debug()
            )?,
            None => write!(f, "The flake was not evaluated. It is {address}.")?,
        }

        f.write_str(
            " Only public http and https addresses are accepted, because a flake can read all of its inputs.",
        )
    }
}

impl core::error::Error for Misplaced {}

fn text<'a>(locked: &'a Value, key: &str) -> Option<&'a str> {
    locked.get(key).and_then(Value::as_str)
}

fn describe(locked: &Value) -> String {
    ["url", "path", "host", "type"]
        .iter()
        .find_map(|key| text(locked, key))
        .unwrap_or("without an address")
        .to_owned()
}

/// The part between the scheme and the path.
fn web_authority(address: &str) -> Option<&str> {
    let address = address
        .strip_prefix("git+")
        .or_else(|| address.strip_prefix("tarball+"))
        .unwrap_or(address);

    address
        .strip_prefix("https://")
        .or_else(|| address.strip_prefix("http://"))?
        .split(['/', '?', '#'])
        .next()
}

/// Without the user and the port.
fn host_of(authority: &str) -> String {
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);

    let host = if host.starts_with('[') {
        host.split_inclusive(']').next()
    } else {
        host.split(':').next()
    };

    let host = host.unwrap_or_default();
    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

/// Also true for a host this cannot read, such as `%6cocalhost`, which curl decodes.
fn is_local(host: &str) -> bool {
    if let Some(inner) = host.strip_prefix('[') {
        return inner
            .strip_suffix(']')
            .and_then(|inner| inner.parse().ok())
            .is_none_or(is_local_v6);
    }

    let plain = host
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));

    let Some((_, last)) = host.rsplit_once('.').filter(|_| plain) else {
        return true;
    };

    // `127.1` and `0x7f.0.0.1` are addresses to curl, and no top level domain starts with a digit.
    if last.is_empty() || last.starts_with(|first: char| first.is_ascii_digit()) {
        return host.parse().map_or(true, is_local_v4);
    }

    LOCAL_NAMES.iter().any(|name| {
        host.strip_suffix(name)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    })
}

const fn is_local_v4(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();

    // 100.64.0.0/10 is the range of provider networks, and of Tailscale.
    first == 0
        || (first == 100 && second & 0xc0 == 64)
        || address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_multicast()
        || address.is_broadcast()
}

fn is_local_v6(address: Ipv6Addr) -> bool {
    address.is_unique_local()
        || address.is_unicast_link_local()
        || address.is_multicast()
        || address.to_ipv4().is_some_and(is_local_v4)
}

#[cfg(test)]
mod tests;
