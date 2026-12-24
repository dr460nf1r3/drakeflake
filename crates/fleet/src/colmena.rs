mod split;
mod status;
mod systems;

use core::time::Duration;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, Invocation, LineSink, SHORT_TIMEOUT};
use drakeflake_render::render_string;
use split::{Split, fails_every_node};
pub use status::{StatusRequest, local_status};

use crate::error::FleetError;
use crate::node::{Broken, Node, parse_nodes};
use crate::summary::{error_summary, failure_summary};
use crate::version::Version;

/// Runs this colmena instead of the one the settings choose, as the self-test does with its stub.
pub const COLMENA_ENV: &str = "DRAKEFLAKE_COLMENA";

const NODE_LIST: &str = include_str!("expr/nodes.nix");
const NODE_RECORD: &str = include_str!("expr/record.nix");
const NODE_ERROR: &str = include_str!("expr/node_error.nix");
/// Each broken node costs one more evaluation, so a hive full of them stops asking after this many.
const ERRORS_READ: usize = 8;
const VERSION_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_OUTPUT: usize = 16 * 1024 * 1024;
const SCHEMA_MISMATCH: &str = "isn't compatible with this version of Colmena.";
const LOAD_FAILED: &str = "Failed to load the hive:";

/// How long one `colmena eval` may take, and who reads its stderr while it runs.
#[derive(Debug, Clone, Copy)]
struct Eval<'a> {
    timeout: Duration,
    output: Option<&'a LineSink>,
    /// Another flake than the one in the folder, as `--config` takes it.
    flake: Option<&'a str>,
}

impl Eval<'_> {
    const QUICK: Self = Self {
        timeout: SHORT_TIMEOUT,
        output: None,
        flake: None,
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colmena {
    program: PathBuf,
}

impl Colmena {
    #[must_use = "the program is only named, nothing runs"]
    pub const fn new(program: PathBuf) -> Self {
        Self { program }
    }

    #[must_use = "only reads the path"]
    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn version(&self, context: &Context) -> Result<Version, FleetError> {
        let captured = context
            .run(
                Invocation::new(&self.program, ["--version"], VERSION_TIMEOUT)
                    .max_output(MAX_OUTPUT),
            )
            .map_err(FleetError::Run)?;

        if !captured.success() {
            return Err(failure(&captured));
        }

        Version::from_output(captured.stdout())
    }

    /// Evaluates the deployment options of every node. Never builds unless the hive uses import-from-derivation.
    pub fn nodes(&self, context: &Context, flake_dir: &Path) -> Result<Vec<Node>, FleetError> {
        let captured = self.eval(context, flake_dir, &node_list_expression(), Eval::QUICK)?;

        let mut nodes = if captured.success() {
            parse_nodes(captured.stdout())?
        } else {
            let split = Split {
                colmena: self,
                context,
                flake_dir,
            };

            let error = failure(&captured);

            if fails_every_node(&error) {
                return Err(error);
            }

            split.nodes(error)?
        };

        for node in nodes
            .iter_mut()
            .filter(|node| node.broken == Some(Broken::default()))
            .take(ERRORS_READ)
        {
            match self.node_error(context, flake_dir, &node.name) {
                Ok(first_line) => node.broken = Some(Broken { first_line }),
                Err(error) if error.is_cancelled() => return Err(error),
                Err(error) => {
                    node.broken = Some(Broken {
                        first_line: Some(error.to_string()),
                    });

                    if error.is_timeout() {
                        break;
                    }
                }
            }
        }

        Ok(nodes)
    }

    /// Evaluates one broken node without `tryEval`, since only the failing run names the error.
    fn node_error(
        &self,
        context: &Context,
        flake_dir: &Path,
        name: &str,
    ) -> Result<Option<String>, FleetError> {
        let captured = self.eval(
            context,
            flake_dir,
            &node_error_expression(name),
            Eval::QUICK,
        )?;

        Ok((!captured.success())
            .then(|| error_summary(captured.stderr()))
            .flatten())
    }

    fn eval(
        &self,
        context: &Context,
        flake_dir: &Path,
        expression: &str,
        Eval {
            timeout,
            output,
            flake,
        }: Eval<'_>,
    ) -> Result<Captured, FleetError> {
        let invocation = Invocation::new(
            &self.program,
            ["--color", "never"]
                .into_iter()
                .chain(flake.into_iter().flat_map(|flake| ["--config", flake]))
                .chain(["eval", "-E", expression]),
            timeout,
        )
        .cwd(Some(flake_dir))
        .max_output(MAX_OUTPUT);

        let invocation = match output {
            Some(sink) => invocation.stderr_lines(sink.clone()),
            None => invocation,
        };

        context.run(invocation).map_err(FleetError::Run)
    }
}

fn node_list_expression() -> String {
    format!("({NODE_LIST}) ({NODE_RECORD})")
}

fn node_error_expression(name: &str) -> String {
    format!("({NODE_ERROR}) ({NODE_RECORD}) {}", render_string(name))
}

pub fn failure(captured: &Captured) -> FleetError {
    let stderr = captured.stderr();
    let line_with = |marker: &str| {
        stderr
            .lines()
            .find(|line| line.contains(marker))
            .map(str::trim)
    };

    if let Some(line) = line_with(SCHEMA_MISMATCH) {
        let line = line.strip_prefix("error:").unwrap_or(line).trim();
        return FleetError::SchemaMismatch(line.to_owned());
    }

    if let Some((_, error)) = line_with(LOAD_FAILED).and_then(|line| line.split_once(LOAD_FAILED)) {
        return FleetError::LoadFailed(error.trim().to_owned());
    }

    FleetError::Failed(failure_summary(stderr))
}

#[cfg(test)]
mod tests;
