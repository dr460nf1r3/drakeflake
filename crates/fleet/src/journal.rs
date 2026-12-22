//! The journal of one unit on one node, read with `journalctl` through `colmena exec`.

use core::time::Duration;
use std::path::Path;

use drakeflake_exec::Context;

use crate::checks::{NodeName, UnitName};
use crate::colmena::{Colmena, failure};
use crate::error::FleetError;
use crate::exec::{Exec, FAILED, SUCCEEDED, UNREACHABLE, exec_args, node_lines};
use crate::quote::remote_command;
use crate::status::clean;

/// Text kept of the end of a log. The rest is cut, since a node decides how much it prints.
pub const MAX_LOG_BYTES: usize = 256 * 1024;
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
/// How the lines of `journalctl` itself start for a user outside `systemd-journal`, `adm` and
/// `wheel`. A log entry starts with its time, so a unit that logs these words does not match.
const NO_ACCESS: [&str; 2] = [
    "No journal files were opened due to insufficient permissions",
    "Hint: You are currently not seeing messages from other users and the system",
];

#[derive(Debug, Clone, Copy)]
pub struct JournalRequest<'a> {
    pub flake_dir: &'a Path,
    pub node: &'a NodeName,
    pub unit: &'a UnitName,
    pub lines: u32,
    pub timeout: Duration,
    pub ssh_config: Option<&'a Path>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Journal {
    /// The log as `journalctl` printed it, and whether it was cut at `MAX_LOG_BYTES`.
    Lines {
        text: String,
        cut: Cut,
    },
    /// The login user may not read the system journal. The app never retries with sudo.
    NoAccess,
    Unreachable,
    Failed(Option<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    Whole,
    AtLimit,
}

impl Colmena {
    /// A run that fails without a line of the node is an error of the hive, not of the node.
    pub fn journal(
        &self,
        context: &Context,
        request: &JournalRequest<'_>,
    ) -> Result<Journal, FleetError> {
        let args = journal_args(request.node, request.unit, request.lines);
        let exec = Exec {
            flake_dir: request.flake_dir,
            timeout: request.timeout,
            ssh_config: request.ssh_config,
            max_output: MAX_OUTPUT,
        };

        let captured = context
            .run(self.exec(&args, &exec))
            .map_err(FleetError::Run)?;

        let stderr = captured.stderr();

        if !captured.success()
            && node_lines(request.node.as_str(), stderr.lines())
                .next()
                .is_none()
        {
            return Err(failure(&captured));
        }

        Ok(journal_of(request.node, stderr.lines(), captured.success()))
    }
}

#[must_use = "the argv is only built"]
pub fn journal_args(node: &NodeName, unit: &UnitName, lines: u32) -> Vec<String> {
    let count = lines.to_string();
    let command = remote_command([
        "journalctl",
        "-u",
        unit.as_str(),
        "-n",
        &count,
        "--no-pager",
        "-o",
        "short-iso",
    ]);

    exec_args(node.as_str(), &command)
}

/// What colmena printed for `node`. Its own end lines are left out of the log.
#[must_use = "only reads the output"]
pub fn journal_of<'a>(
    node: &NodeName,
    output: impl IntoIterator<Item = &'a str>,
    succeeded: bool,
) -> Journal {
    let lines: Vec<&str> = node_lines(node.as_str(), output).collect();

    if lines
        .iter()
        .any(|line| NO_ACCESS.iter().any(|hint| line.starts_with(hint)))
    {
        return Journal::NoAccess;
    }

    let end = lines.iter().rev().find(|line| line.starts_with(FAILED));

    if !succeeded || end.is_some() {
        if end.is_some_and(|line| line.trim() == UNREACHABLE) {
            return Journal::Unreachable;
        }

        return Journal::Failed(
            lines
                .iter()
                .rev()
                .map(|line| line.trim())
                .find(|line| !line.is_empty() && !line.starts_with(FAILED))
                .and_then(clean),
        );
    }

    let body: Vec<&str> = lines
        .into_iter()
        .filter(|line| line.trim() != SUCCEEDED)
        .collect();

    capped(body.join("\n").trim_matches('\n'))
}

fn capped(text: &str) -> Journal {
    if text.len() <= MAX_LOG_BYTES {
        return Journal::Lines {
            text: text.to_owned(),
            cut: Cut::Whole,
        };
    }

    let start = text.ceil_char_boundary(text.len() - MAX_LOG_BYTES);
    let (_, tail) = text.split_at(start);
    let whole_lines = tail.split_once('\n').map_or(tail, |(_, rest)| rest);

    Journal::Lines {
        text: whole_lines.to_owned(),
        cut: Cut::AtLimit,
    }
}

#[cfg(test)]
mod tests;
