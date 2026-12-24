//! The status check after a deploy, which is the health check for a goal that activates.

use core::time::Duration;
use std::collections::BTreeMap;
use std::time::Instant;

use drakeflake_fleet::{
    Activation, Colmena, Escalation, Health, NodeOptions, NodeProgress, Reach, health,
};

use super::super::check::NodeCheck;
use super::before::Before;
use super::{Applied, Deploy, Report};
use crate::hub::operations::Exclusive;

/// Between two checks of a node that is offline or still starting.
const RETRY_EVERY: Duration = Duration::from_secs(5);
const CANCEL_POLL: Duration = Duration::from_millis(200);

/// How long the health check may wait for a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    Plain,
    /// A node came back from a reboot, so its services may still be starting.
    AfterReboot,
}

impl Wait {
    /// Twice the setting after a reboot. colmena waits for the boot itself, so the extra time
    /// goes to units that start late.
    #[must_use = "only computes the time"]
    pub const fn timeout(self, setting: Duration) -> Duration {
        match self {
            Self::Plain => setting,
            Self::AfterReboot => setting.saturating_mul(2),
        }
    }
}

/// What the wait between two checks ended with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Retry {
    Now,
    TimedOut,
    Cancelled,
}

/// The health of every node the deploy activated, and the nodes it could not record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HealthReport {
    pub nodes: BTreeMap<String, Health>,
    pub unrecorded: Vec<String>,
}

/// What the health check compares: the state before the deploy and what `colmena apply` did.
pub struct Ran<'a> {
    pub before: &'a Before,
    pub applied: &'a Applied,
}

impl Ran<'_> {
    fn health_of(&self, name: &str, reach: &BTreeMap<String, Reach>) -> Health {
        let reach = reach
            .get(name)
            .cloned()
            .unwrap_or(Reach::Failed(Escalation::NotInvolved, None));

        health(
            self.before.statuses.get(name),
            &reach,
            self.applied.built.get(name),
        )
    }
}

impl Deploy<'_> {
    fn has_timer(&self) -> bool {
        self.runs
            .iter()
            .any(|run| run.activation != Activation::Colmena)
    }

    /// The nodes colmena deployed with a goal that runs the new system, and how long to wait.
    pub(super) fn to_check(&self, applied: &Applied) -> (Vec<String>, Wait) {
        let options = |name: &str| self.options_of(name);

        let pending: Vec<String> = applied
            .states
            .iter()
            .filter(|(name, state)| {
                **state == NodeProgress::Done
                    && options(name).is_some_and(NodeOptions::runs_new_system)
            })
            .map(|(name, _)| name.clone())
            .collect();

        let rebooted = pending
            .iter()
            .any(|name| options(name).is_some_and(|node| node.reboot));

        let wait = if rebooted {
            Wait::AfterReboot
        } else {
            Wait::Plain
        };

        (pending, wait)
    }
}

impl Exclusive {
    /// Checks every deployed node again. A node that `colmena apply` activated also gets its
    /// health, and one that is offline or starting is checked again until `health_timeout`.
    /// The result never rolls back by itself.
    pub(super) fn check_after(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        ran: &Ran<'_>,
        report: &Report,
    ) -> HealthReport {
        let (mut pending, wait) = deploy.to_check(ran.applied);

        let mut asked: Vec<String> = deploy
            .nodes
            .iter()
            .map(|name| name.as_str().to_owned())
            .collect();

        let mut found = HealthReport {
            nodes: BTreeMap::new(),
            unrecorded: ran.before.unrecorded.clone(),
        };

        let timeout = wait.timeout(self.session().fleet_settings().health_timeout());
        let deadline = Instant::now() + timeout;

        // A node with a safety timer goes back without a verdict, so a new load must not end its check.
        let until_load;
        let nix = if deploy.has_timer() {
            self.nix()
        } else {
            until_load = self.hub().nix_with(self.session().scoped_token());
            &until_load
        };

        let check = NodeCheck {
            colmena,
            dir: deploy.dir,
            nix,
            when: "after the deploy",
        };

        loop {
            let Ok(reach) = self.check_nodes(&check, &asked, report) else {
                self.stop_waiting(&mut found, &pending);
                break;
            };

            for name in &pending {
                found
                    .nodes
                    .insert(name.clone(), ran.health_of(name, &reach));
            }

            pending.retain(|name| found.nodes.get(name).is_some_and(Health::is_pending));

            if pending.is_empty() {
                break;
            }

            match self.wait_for_retry(deadline) {
                Retry::Now => {}
                Retry::TimedOut => break,
                Retry::Cancelled => {
                    self.stop_waiting(&mut found, &pending);
                    break;
                }
            }

            self.console().log(format!(
                "Fleet: waiting for {} to come back after the deploy.",
                pending.join(", ")
            ));
            asked.clone_from(&pending);
        }

        self.settled(found)
    }

    /// Sleeps until the next check.
    fn wait_for_retry(&self, deadline: Instant) -> Retry {
        if self.is_cancelled() {
            Retry::Cancelled
        } else if Instant::now() + RETRY_EVERY >= deadline {
            Retry::TimedOut
        } else if self.pause(RETRY_EVERY) {
            Retry::Now
        } else {
            Retry::Cancelled
        }
    }

    /// `false` when a cancel ended the sleep.
    pub(in crate::hub::fleet) fn pause(&self, time: Duration) -> bool {
        let wake = Instant::now() + time;

        while Instant::now() < wake {
            if self.is_cancelled() {
                return false;
            }

            std::thread::sleep(CANCEL_POLL);
        }

        true
    }

    /// The nodes still waited for get no verdict, since nothing read them to the end.
    fn stop_waiting(&self, found: &mut HealthReport, pending: &[String]) {
        for name in pending {
            found.nodes.remove(name);
        }

        if pending.is_empty() {
            return;
        }

        let why = if self.is_cancelled() {
            "the run was cancelled"
        } else {
            "the flake was loaded again"
        };

        self.console().warn(format!(
            "Fleet: the health check of {} stopped, because {why}. Check the status to see how they are.",
            pending.join(", ")
        ));
    }

    /// A node still pending at the deadline counts as unhealthy.
    fn settled(&self, mut found: HealthReport) -> HealthReport {
        found.nodes = found
            .nodes
            .into_iter()
            .map(|(name, node)| (name, node.settle()))
            .collect();

        for (name, node) in &found.nodes {
            if *node == Health::Healthy {
                self.console()
                    .log(format!("Fleet: {name} is healthy after the deploy."));
            } else {
                self.console().warn(format!(
                    "Fleet: {name} is not healthy after the deploy. The Fleet page offers a roll back where a record exists."
                ));
            }
        }

        found
    }
}
