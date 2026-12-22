use std::path::Path;

use drakeflake_fleet::{Node, SshTarget};

use crate::hub::argv::arg;
use crate::hub::terminal::{command_line, wait_after};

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

/// The script a terminal runs to log in to `node`, built from the hive values only.
pub fn node_terminal_script(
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
