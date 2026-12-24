use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_exec::{Context, LONG_TIMEOUT, LineSink};
use drakeflake_render::render_string;

use super::{Colmena, ERRORS_READ, Eval, failure};
use crate::checks::{NodeName, StorePath};
use crate::error::FleetError;
use crate::expected::Expected;
use crate::summary::error_summary;

/// Nodes that may time out on their own before the comparison gives up on the hive.
const TIMEOUTS_KEPT: usize = 2;
const SYSTEM: &str = include_str!("../expr/system.nix");
const SYSTEMS: &str = include_str!("../expr/systems.nix");
const BARE_SYSTEMS: &str = include_str!("../expr/bare_systems.nix");
const NODE_SYSTEM: &str = include_str!("../expr/node_system.nix");

impl Colmena {
    /// The out path of every node's system. A hive that imports from derivations builds them here, so
    /// this runs only when the user asks. A node that does not evaluate gets its own result.
    ///
    /// `names` are the nodes of the node list. They are evaluated one by one when the whole hive
    /// fails, as it does when a derivation that one node imports from does not build.
    ///
    /// `output` gets colmena's and Nix's stderr line by line, so a long build shows while it runs.
    pub fn expected_systems(
        &self,
        context: &Context,
        flake_dir: &Path,
        names: &[String],
        output: Option<&LineSink>,
    ) -> Result<BTreeMap<String, Expected>, FleetError> {
        let captured = self.eval(
            context,
            flake_dir,
            &systems_expression(),
            Eval {
                timeout: LONG_TIMEOUT,
                output,
                flake: None,
            },
        )?;

        if !captured.success() {
            let error = failure(&captured);

            if matches!(
                error,
                FleetError::SchemaMismatch(_) | FleetError::LoadFailed(_)
            ) || names.is_empty()
            {
                return Err(error);
            }

            log::info!(
                "the systems of the hive do not evaluate together, so each of {} nodes runs alone: {error}",
                names.len()
            );

            return self.each_alone(context, flake_dir, names, output);
        }

        let found: BTreeMap<String, Option<String>> =
            serde_json::from_str(captured.stdout()).map_err(FleetError::BadOutput)?;

        let mut errors_left = ERRORS_READ;

        found
            .into_iter()
            .map(|(name, path)| {
                let expected = match path {
                    Some(path) => Expected::from_path(&path),
                    None if errors_left > 0 => {
                        errors_left -= 1;

                        self.node_system(context, flake_dir, &name, output)
                            .or_else(|error| {
                                if error.is_timeout() {
                                    errors_left = 0;
                                }

                                broken_by(error)
                            })?
                    }
                    None => Expected::Broken(None),
                };

                Ok((name, expected))
            })
            .collect()
    }

    /// The out path of each of `names` without its recorded commit, so two commits can be compared.
    ///
    /// `flake` is the reference to read, by default the folder as it is on disk. A node that is
    /// missing or does not evaluate there is left out.
    pub fn bare_systems(
        &self,
        context: &Context,
        flake_dir: &Path,
        flake: Option<&str>,
        names: &[NodeName],
    ) -> Result<BTreeMap<String, StorePath>, FleetError> {
        let captured = self.eval(
            context,
            flake_dir,
            &bare_expression(names),
            Eval {
                timeout: LONG_TIMEOUT,
                output: None,
                flake,
            },
        )?;

        if !captured.success() {
            return Err(failure(&captured));
        }

        let found: BTreeMap<String, Option<String>> =
            serde_json::from_str(captured.stdout()).map_err(FleetError::BadOutput)?;

        Ok(found
            .into_iter()
            .filter_map(|(name, path)| Some((name, path?.parse().ok()?)))
            .collect())
    }

    fn each_alone(
        &self,
        context: &Context,
        flake_dir: &Path,
        names: &[String],
        output: Option<&LineSink>,
    ) -> Result<BTreeMap<String, Expected>, FleetError> {
        let mut timeouts_left = TIMEOUTS_KEPT;

        names
            .iter()
            .map(|name| {
                let expected = match self.node_system(context, flake_dir, name, output) {
                    Err(error) if error.is_timeout() && timeouts_left == 0 => return Err(error),
                    Err(error) => {
                        timeouts_left -= usize::from(error.is_timeout());
                        broken_by(error)?
                    }
                    Ok(expected) => expected,
                };

                Ok((name.clone(), expected))
            })
            .collect()
    }

    /// One node without `tryEval`, so a failure names its cause.
    fn node_system(
        &self,
        context: &Context,
        flake_dir: &Path,
        name: &str,
        output: Option<&LineSink>,
    ) -> Result<Expected, FleetError> {
        let captured = self.eval(
            context,
            flake_dir,
            &node_system_expression(name),
            Eval {
                timeout: LONG_TIMEOUT,
                output,
                flake: None,
            },
        )?;

        if !captured.success() {
            return Ok(Expected::Broken(error_summary(captured.stderr())));
        }

        let path: String =
            serde_json::from_str(captured.stdout()).map_err(FleetError::BadOutput)?;

        Ok(Expected::from_path(&path))
    }
}

/// Only a cancel ends the comparison. Any other error belongs to the node that ran alone.
fn broken_by(error: FleetError) -> Result<Expected, FleetError> {
    if error.is_cancelled() {
        Err(error)
    } else {
        Ok(Expected::Broken(Some(error.to_string())))
    }
}

fn systems_expression() -> String {
    format!("({SYSTEMS}) ({SYSTEM})")
}

fn bare_expression(names: &[NodeName]) -> String {
    let names: Vec<String> = names
        .iter()
        .map(|name| render_string(name.as_str()))
        .collect();

    format!("({BARE_SYSTEMS}) [ {} ]", names.join(" "))
}

fn node_system_expression(name: &str) -> String {
    format!("({NODE_SYSTEM}) ({SYSTEM}) {}", render_string(name))
}

#[cfg(test)]
mod tests;
