//! One `colmena exec`: its argv, its environment and the lines it ends each node with.

use core::time::Duration;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use drakeflake_exec::{Invocation, LineSink};

use crate::colmena::Colmena;
use crate::ssh::SSH_CONFIG_ENV;
use crate::status::labelled;

pub const FAILED: &str = "Failed: ";
pub const SUCCEEDED: &str = "Succeeded";
/// colmena's last line for a node that ssh could not reach (ssh's own errors exit 255).
pub const UNREACHABLE: &str = "Failed: Child process exited with error code: 255";
/// colmena evaluates the hive and runs `nix flake metadata` before it reaches any node.
const EVALUATION_ALLOWANCE: Duration = Duration::from_mins(2);

const MAX_COLLECTED: usize = 16 * 1024 * 1024;

/// The stderr of a run whose reply can be lost. A node decides how much it prints, so it is bounded.
#[derive(Default)]
pub struct Collected(Arc<Mutex<String>>);

impl Collected {
    pub fn sink(&self) -> LineSink {
        let shared = Arc::clone(&self.0);

        LineSink::new(move |line| {
            let mut text = shared.lock().unwrap_or_else(PoisonError::into_inner);

            if text.len() + line.len() < MAX_COLLECTED {
                text.push_str(line);
                text.push('\n');
            }
        })
    }

    pub fn text(&self) -> String {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Where a `colmena exec` runs and how long the command itself may take.
#[derive(Debug, Clone, Copy)]
pub struct Exec<'a> {
    pub flake_dir: &'a Path,
    pub timeout: Duration,
    pub ssh_config: Option<&'a Path>,
    pub max_output: usize,
}

impl Colmena {
    pub(crate) fn exec<'a>(&self, args: &[String], exec: &Exec<'a>) -> Invocation<'a> {
        let invocation = Invocation::new(
            self.program(),
            args.iter().map(String::as_str),
            exec.timeout + EVALUATION_ALLOWANCE,
        )
        .cwd(Some(exec.flake_dir))
        .max_output(exec.max_output);

        match exec.ssh_config {
            Some(path) => invocation.env(SSH_CONFIG_ENV, path),
            None => invocation,
        }
    }
}

/// The arguments after the colmena program. `colmena exec` hands its words to ssh unquoted, so
/// `command` is one word whose parts are already quoted for the node's shell.
#[must_use = "the argv is only built"]
pub fn exec_args(on: &str, command: &str) -> Vec<String> {
    [
        "--color",
        "never",
        "exec",
        "--verbose",
        "--on",
        on,
        "--",
        command,
    ]
    .map(str::to_owned)
    .into()
}

/// What `node` said, without the `<node> | ` prefix. Lines of other nodes and colmena's own are left out.
pub fn node_lines<'a>(
    node: &str,
    output: impl IntoIterator<Item = &'a str>,
) -> impl Iterator<Item = &'a str> {
    output
        .into_iter()
        .filter_map(labelled)
        .filter(move |(label, _)| *label == node)
        .map(|(_, text)| text)
}
