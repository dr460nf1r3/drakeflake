//! Where nixos-anywhere logs in. The target is typed in the sheet, so it is checked like a hive value.

use core::net::IpAddr;

use crate::checks::Refused;
use crate::target::{bare, valid_host, valid_user};

pub const DEFAULT_SSH_PORT: u16 = 22;
const LOCAL_NAMES: [&str; 3] = ["localhost", "localhost.localdomain", "ip6-localhost"];

/// What this machine's network says, so tests need none.
#[derive(Clone, Copy)]
pub struct Network<'a> {
    /// Nothing for a name it cannot resolve.
    pub resolve: &'a dyn Fn(&str) -> Vec<IpAddr>,
    /// NixOS resolves its own host name to 127.0.0.2 only, so the name does not give every address.
    pub has_address: &'a dyn Fn(IpAddr) -> bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapTarget {
    host: String,
    user: String,
    port: u16,
    forwarded: bool,
}

impl BootstrapTarget {
    /// A host, user or port that could read as an ssh option, or port 0, is refused.
    pub fn new(host: &str, user: &str, port: u16) -> Result<Self, Refused> {
        if valid_host(host) && valid_user(user) && port > 0 {
            Ok(Self {
                host: host.to_owned(),
                user: user.to_owned(),
                port,
                forwarded: false,
            })
        } else {
            Err(Refused)
        }
    }

    /// Whether something in front of the node passes the port on, so the installer answers there too.
    #[must_use = "returns the changed target"]
    pub const fn with_forwarded_port(mut self, forwarded: bool) -> Self {
        self.forwarded = forwarded;
        self
    }

    #[must_use = "only reads the host"]
    pub fn host(&self) -> &str {
        &self.host
    }

    #[must_use = "only reads the port"]
    pub const fn port(&self) -> u16 {
        self.port
    }

    pub(super) fn port_args(&self) -> Vec<String> {
        let port = self.port.to_string();

        match (self.port, self.forwarded) {
            (DEFAULT_SSH_PORT, _) => Vec::new(),
            (_, false) => vec!["--ssh-port".to_owned(), port],
            (_, true) => vec![
                "--ssh-port".to_owned(),
                port.clone(),
                "--post-kexec-ssh-port".to_owned(),
                port,
            ],
        }
    }

    /// `user@host` for `--target-host`. An IPv6 address goes without its brackets, as ssh reads it.
    #[must_use = "only formats the login"]
    pub fn login(&self) -> String {
        format!("{}@{}", self.user, bare(&self.host))
    }
}

/// Whether `host` is this machine: a local name, a loopback address, or an address that the
/// local host name resolves to as well or that `network` finds on an interface.
#[must_use = "only compares addresses"]
pub fn is_local_target(host: &str, local_host: Option<&str>, network: &Network<'_>) -> bool {
    let resolve = network.resolve;
    let host = bare(host);
    let local_host = local_host.filter(|local| !local.is_empty());

    let named_local = LOCAL_NAMES
        .iter()
        .chain(local_host.as_slice())
        .any(|name| name.eq_ignore_ascii_case(host));

    if named_local {
        return true;
    }

    let found: Vec<IpAddr> = host
        .parse::<IpAddr>()
        .map_or_else(|_| resolve(host), |address| vec![address]);

    if found
        .iter()
        .any(|address| address.is_loopback() || address.is_unspecified())
    {
        return true;
    }

    let ours = local_host.map(resolve).unwrap_or_default();
    found
        .iter()
        .any(|address| ours.contains(address) || (network.has_address)(*address))
}

#[cfg(test)]
mod tests;
