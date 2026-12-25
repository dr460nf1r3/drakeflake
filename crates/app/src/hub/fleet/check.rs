//! The status check inside a run that holds the operation slot.

use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_flake::Nix;
use drakeflake_fleet::{Colmena, Reach};

use super::deploy::Report;
use super::status::{remote, status_now};
use super::{FleetMsg, FleetProblem};
use crate::hub::operations::Exclusive;

/// How a deploy, a review, a roll back or an install checks the nodes it reached.
pub struct NodeCheck<'a> {
    /// The one the operation runs, so a changed lock never swaps it half way.
    pub colmena: &'a Colmena,
    pub dir: &'a Path,
    /// With its own cancel token, since a check after a cancelled run still has to finish.
    pub nix: &'a Nix,
    /// Names the check in the Console, as in "the status check after the deploy".
    pub when: &'static str,
}

/// The check was cancelled, so it says nothing about the nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

impl Exclusive {
    /// Marks the rows of `names` as being checked until the status or the cancel arrives.
    pub(super) fn check_nodes(
        &self,
        check: &NodeCheck<'_>,
        names: &[String],
        report: &Report,
    ) -> Result<BTreeMap<String, Reach>, Stopped> {
        let nodes = remote(names.iter().cloned());

        report(FleetMsg::Checking(names.to_vec()));

        let status = status_now(self.hub(), check.nix, check.dir, &nodes, &|| {
            Ok(check.colmena.clone())
        });

        if status
            .problem
            .as_ref()
            .is_some_and(FleetProblem::is_cancelled)
        {
            log::debug!("the status check {} was cancelled", check.when);
            report(FleetMsg::Checking(Vec::new()));
            return Err(Stopped);
        }

        if let Some(problem) = &status.problem {
            self.console().warn(format!(
                "Fleet: the status check {} failed: {problem}",
                check.when
            ));
        }

        let reach = status.reach.clone();
        report(FleetMsg::Status(status));
        Ok(reach)
    }
}
