use std::path::{Path, PathBuf};

use drakeflake_fleet::{Node, SshTarget};

use crate::hub::argv::arg;
use crate::hub::terminal::{self, command_line, wait_after};
use crate::hub::{Hub, HubError};

/// Why a node gets no terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoTerminal {
    ThisMachine,
    LocalOnly,
    /// The host, user or port in the hive fails its check.
    UnsafeTarget,
}

impl core::fmt::Display for NoTerminal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::ThisMachine => "This node is this machine. Open a terminal here instead.",
            Self::LocalOnly => "This node has no target host to log in to.",
            Self::UnsafeTarget => {
                "The target host, user or port of this node cannot be passed to ssh safely."
            }
        })
    }
}

impl core::error::Error for NoTerminal {}

/// Opens a terminal that logs in to `node` with ssh, and returns the script it runs.
pub fn open_terminal(hub: &Hub, node: &Node, local_host: Option<&str>) -> Result<String, HubError> {
    let user_config = std::env::var_os(drakeflake_fleet::SSH_CONFIG_ENV).map(PathBuf::from);
    let script = node_terminal_script(node, local_host, user_config.as_deref())
        .map_err(|refusal| HubError::invalid(refusal.to_string()))?;

    terminal::open(&script).map_err(|error| HubError::Library(Box::new(error)))?;
    hub.log(format!("Opened a terminal with ssh to {}", node.name));
    Ok(script)
}

/// The script a terminal runs to log in to `node`, built from the hive values only.
fn node_terminal_script(
    node: &Node,
    local_host: Option<&str>,
    user_config: Option<&Path>,
) -> Result<String, NoTerminal> {
    if node.is_this_machine(local_host) {
        return Err(NoTerminal::ThisMachine);
    }

    if node.target().is_none() {
        return Err(NoTerminal::LocalOnly);
    }

    let target = SshTarget::try_from(node).map_err(|_refused| NoTerminal::UnsafeTarget)?;
    let words: Vec<_> = target.ssh_args(user_config).iter().map(arg).collect();

    Ok(wait_after(&command_line(&words)))
}

#[cfg(test)]
mod tests;
