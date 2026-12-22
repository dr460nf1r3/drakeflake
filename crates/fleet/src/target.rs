//! Where `ssh` logs in for a terminal on a node. Every part comes from the hive and is checked
//! here, so nothing of it can read as an ssh option.

use std::path::Path;

use crate::checks::Refused;
use crate::node::Node;

const HOST_EXTRA: &str = ".-_:[]";
const USER_EXTRA: &str = "_-";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshTarget {
    host: String,
    user: Option<String>,
    port: Option<u16>,
}

impl TryFrom<&Node> for SshTarget {
    type Error = Refused;

    /// A node without a host, or with a host, user or port that fails its check, has no target.
    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let host = node
            .target_host
            .as_deref()
            .filter(|host| valid_host(host))
            .ok_or(Refused)?;

        let user = node
            .target_user
            .as_deref()
            .map(|user| valid_user(user).then(|| user.to_owned()).ok_or(Refused))
            .transpose()?;

        let port = node
            .target_port
            .map(|port| (port > 0).then_some(port).ok_or(Refused))
            .transpose()?;

        Ok(Self {
            host: host.to_owned(),
            user,
            port,
        })
    }
}

impl SshTarget {
    /// `ssh` with the user's own `SSH_CONFIG_FILE` when one is set. The host comes after `--`.
    #[must_use = "the argv is only built"]
    pub fn ssh_args(&self, config: Option<&Path>) -> Vec<String> {
        let mut args = vec!["ssh".to_owned()];

        if let Some(config) = config {
            args.extend(["-F".to_owned(), config.to_string_lossy().into_owned()]);
        }

        if let Some(user) = &self.user {
            args.extend(["-l".to_owned(), user.clone()]);
        }

        if let Some(port) = self.port {
            args.extend(["-p".to_owned(), port.to_string()]);
        }

        args.extend(["--".to_owned(), bare(&self.host).to_owned()]);
        args
    }
}

/// An IPv6 address without the brackets a hive may write it in, as ssh reads it.
pub fn bare(host: &str) -> &str {
    host.strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .unwrap_or(host)
}

pub fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || HOST_EXTRA.contains(ch))
}

pub fn valid_user(user: &str) -> bool {
    let mut chars = user.chars();

    chars
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || USER_EXTRA.contains(ch))
}

#[cfg(test)]
mod tests;
