//! The open ports of a system, from the rules NixOS writes for iptables or nftables.

use core::fmt;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::store_file;

const UNITS: &str = "etc/systemd/system";
/// The unit of each backend, and the file with its rules.
const BACKENDS: [(&str, &str, Reader); 2] = [
    (
        "firewall.service",
        "-firewall-start/bin/firewall-start",
        iptables,
    ),
    ("nftables.service", "-nftables-rules", nftables),
];

type Reader = fn(&str) -> Vec<Port>;

/// Ports of one rule, for example `22/tcp` or `4000-4010/udp on wg0`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Port {
    pub ports: String,
    pub protocol: &'static str,
    /// `None` for every interface.
    pub interface: Option<String>,
}

impl fmt::Display for Port {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.ports, self.protocol)?;

        self.interface
            .as_ref()
            .map_or(Ok(()), |interface| write!(f, " on {interface}"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirewallChange {
    TurnedOn,
    TurnedOff,
    Ports {
        opened: Vec<Port>,
        closed: Vec<Port>,
    },
}

pub fn change(before: &Path, after: &Path) -> Option<FirewallChange> {
    match (open_ports(before), open_ports(after)) {
        (None, None) => None,
        (None, Some(_)) => Some(FirewallChange::TurnedOn),
        (Some(_), None) => Some(FirewallChange::TurnedOff),
        (Some(old), Some(new)) => {
            let only_in = |some: &BTreeSet<Port>, other: &BTreeSet<Port>| {
                some.difference(other).cloned().collect::<Vec<_>>()
            };

            let (opened, closed) = (only_in(&new, &old), only_in(&old, &new));
            (!opened.is_empty() || !closed.is_empty())
                .then_some(FirewallChange::Ports { opened, closed })
        }
    }
}

/// `None` without a firewall.
fn open_ports(system: &Path) -> Option<BTreeSet<Port>> {
    BACKENDS.iter().find_map(|(unit, rules, read)| {
        let unit = fs::read_to_string(system.join(UNITS).join(unit)).ok()?;
        let rules = fs::read_to_string(store_file(&unit, rules)?).ok()?;

        // The nftables unit stays without a firewall, and loads other tables or none.
        rules
            .contains("nixos-fw")
            .then(|| read(&rules).into_iter().collect())
    })
}

fn protocol(word: &str) -> Option<&'static str> {
    ["tcp", "udp"].into_iter().find(|known| *known == word)
}

fn iptables(rules: &str) -> Vec<Port> {
    rules
        .lines()
        .filter_map(|line| {
            let after = |flag: &str| {
                line.split_whitespace()
                    .skip_while(|word| *word != flag)
                    .nth(1)
            };

            if after("-A") != Some("nixos-fw") || after("-j") != Some("nixos-fw-accept") {
                return None;
            }

            Some(Port {
                ports: after("--dport")?.replace(':', "-"),
                protocol: protocol(after("-p")?)?,
                interface: after("-i").map(str::to_owned),
            })
        })
        .collect()
}

/// Reads the rules `[iifname <name>] tcp dport { 22, 4000-4010 } accept`.
fn nftables(rules: &str) -> Vec<Port> {
    rules
        .lines()
        .filter_map(|line| {
            let (matched, rest) = line.trim().split_once(" dport { ")?;
            let list = rest.strip_suffix(" } accept")?;

            let (interface, word) = match matched.rsplit_once(' ') {
                Some((interface, word)) => {
                    let name = interface.strip_prefix("iifname ")?.trim();
                    (Some(name.trim_matches('"').to_owned()), word)
                }
                None => (None, matched),
            };

            let protocol = protocol(word)?;

            Some(list.split(',').map(move |ports| Port {
                ports: ports.trim().to_owned(),
                protocol,
                interface: interface.clone(),
            }))
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests;
