//! The node list of a hive whose combined evaluation fails, as one error that `tryEval` cannot catch is enough for.

use core::time::Duration;
use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use drakeflake_exec::{Context, SHORT_TIMEOUT};
use drakeflake_render::render_string;

use super::{Colmena, Eval, NODE_LIST, NODE_RECORD, failure};
use crate::error::FleetError;
use crate::node::{Broken, Node, parse_nodes};

const NODE_NAMES: &str = include_str!("../expr/node_names.nix");
/// Groups evaluated after the combined run failed. Halving finds one bad node among 50 in about 12.
const MAX_GROUPS: usize = 32;
/// All evaluations of the split together, however many nodes are bad.
const MAX_TIME: Duration = Duration::from_mins(6);
const NOT_REACHED: &str = "Not evaluated: too many other nodes of this hive fail.";

/// One hive whose list is read in halves until every bad node stands alone.
pub struct Split<'a> {
    pub colmena: &'a Colmena,
    pub context: &'a Context,
    pub flake_dir: &'a Path,
}

impl Split<'_> {
    /// `combined` is the error of the evaluation of all nodes, and the answer when not even the names evaluate.
    pub fn nodes(&self, combined: FleetError) -> Result<Vec<Node>, FleetError> {
        let deadline = Instant::now() + MAX_TIME;

        let names = match self.names(deadline) {
            Ok(names) => names,
            Err(error) if error.is_cancelled() => return Err(error),
            Err(_) => return Err(combined),
        };

        log::info!(
            "the {} nodes of the hive do not evaluate together, so they run in groups: {combined}",
            names.len()
        );

        let mut nodes = Vec::with_capacity(names.len());
        let mut groups = VecDeque::from(halves(&names));

        for _ in 0..MAX_GROUPS {
            if deadline.saturating_duration_since(Instant::now()).is_zero() {
                break;
            }

            let Some(group) = groups.pop_front() else {
                break;
            };

            match (self.group(group, deadline), group) {
                (Ok(found), _) => nodes.extend(found),
                (Err(error), _) if fails_every_node(&error) => return Err(error),
                (Err(error), [name]) => nodes.push(broken(name, reason(error))),
                (Err(_), _) => groups.extend(halves(group)),
            }
        }

        nodes.extend(
            groups
                .into_iter()
                .flatten()
                .map(|name| broken(name, NOT_REACHED.to_owned())),
        );
        nodes.sort_by(|left, right| left.name.cmp(&right.name));

        Ok(nodes)
    }

    fn names(&self, deadline: Instant) -> Result<Vec<String>, FleetError> {
        serde_json::from_str(&self.eval(NODE_NAMES, deadline)?).map_err(FleetError::BadOutput)
    }

    fn group(&self, names: &[String], deadline: Instant) -> Result<Vec<Node>, FleetError> {
        parse_nodes(&self.eval(&group_expression(names), deadline)?)
    }

    fn eval(&self, expression: &str, deadline: Instant) -> Result<String, FleetError> {
        let left = deadline.saturating_duration_since(Instant::now());
        let captured = self.colmena.eval(
            self.context,
            self.flake_dir,
            expression,
            Eval {
                timeout: SHORT_TIMEOUT.min(left),
                output: None,
                flake: None,
            },
        )?;

        if captured.success() {
            Ok(captured.stdout().to_owned())
        } else {
            Err(failure(&captured))
        }
    }
}

pub const fn fails_every_node(error: &FleetError) -> bool {
    error.is_cancelled()
        || matches!(
            error,
            FleetError::SchemaMismatch(_) | FleetError::LoadFailed(_)
        )
}

fn reason(error: FleetError) -> String {
    match error {
        FleetError::Failed(summary) => summary,
        other @ (FleetError::Run(_)
        | FleetError::UnknownVersion(_)
        | FleetError::SchemaMismatch(_)
        | FleetError::LoadFailed(_)
        | FleetError::BadOutput(_)) => other.to_string(),
    }
}

fn broken(name: &str, reason: String) -> Node {
    Node {
        name: name.to_owned(),
        broken: Some(Broken {
            first_line: Some(reason),
        }),
        ..Node::default()
    }
}

fn halves(names: &[String]) -> Vec<&[String]> {
    names.chunks(names.len().div_ceil(2).max(1)).collect()
}

fn group_expression(names: &[String]) -> String {
    let names: Vec<String> = names.iter().map(|name| render_string(name)).collect();

    format!(
        "{{ nodes, lib, ... }}: ({NODE_LIST}) ({NODE_RECORD}) {{ inherit lib; nodes = lib.getAttrs [ {} ] nodes; }}",
        names.join(" ")
    )
}

#[cfg(test)]
mod tests;
