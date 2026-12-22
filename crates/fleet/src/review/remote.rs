//! The comparison of a node that builds on itself. It runs on the node through `colmena exec`,
//! because neither system has to be in the store of this machine.

use core::iter;
use core::time::Duration;
use std::path::Path;

use drakeflake_exec::Context;

use super::{DIFF_TIMEOUT, MAX_OUTPUT, NotComparable, Review, changes_of, diff_args, nix_cause};
use crate::checks::{NodeName, StorePath};
use crate::colmena::Colmena;
use crate::exec::{Exec, FAILED, SUCCEEDED, exec_args, node_lines};
use crate::quote::remote_command;

#[derive(Debug, Clone, Copy)]
pub struct RemoteDiff<'a> {
    pub flake_dir: &'a Path,
    pub node: &'a NodeName,
    pub running: &'a StorePath,
    pub built: &'a StorePath,
    /// ssh's part of the time limit, on top of the comparison itself.
    pub timeout: Duration,
    pub ssh_config: Option<&'a Path>,
}

impl Colmena {
    /// Reads both closures on the node and changes nothing there.
    #[must_use = "only reads the systems"]
    pub fn review_on_node(&self, context: &Context, request: &RemoteDiff<'_>) -> Review {
        let diff = diff_args(request.running, request.built);
        let command = remote_command(iter::once("nix").chain(diff.iter().map(String::as_str)));
        let args = exec_args(request.node.as_str(), &command);
        let exec = Exec {
            flake_dir: request.flake_dir,
            timeout: request.timeout + DIFF_TIMEOUT,
            ssh_config: request.ssh_config,
            max_output: MAX_OUTPUT,
        };

        match context.run(self.exec(&args, &exec)) {
            Ok(captured) => review_of(request.node, captured.stderr(), captured.success()),
            Err(error) => not_comparable(error.to_string()),
        }
    }
}

/// colmena merges the node's output streams, so warnings of the node's nix sit between the changes.
fn review_of(node: &NodeName, stderr: &str, succeeded: bool) -> Review {
    let said: Vec<&str> = node_lines(node.as_str(), stderr.lines()).collect();

    if said.is_empty() {
        return not_comparable(nix_cause(stderr));
    }

    let failed = !succeeded || said.iter().any(|line| line.starts_with(FAILED));
    let body = said
        .into_iter()
        .filter(|line| !line.starts_with(FAILED) && line.trim() != SUCCEEDED);

    if failed {
        return not_comparable(nix_cause(&body.collect::<Vec<_>>().join("\n")));
    }

    let (lines, cut) = changes_of(body.filter(|line| !is_warning(line)));
    Review::Changes { lines, cut }
}

const fn not_comparable(cause: String) -> Review {
    Review::NotComparable(NotComparable::BuiltElsewhere(Some(cause)))
}

/// ssh writes the word with a capital letter, nix without.
fn is_warning(line: &str) -> bool {
    const WARNING: &str = "warning:";

    line.trim_start()
        .get(..WARNING.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(WARNING))
}

#[cfg(test)]
mod tests;
