//! The restart of one group: every node has to boot again and turn out healthy.

use std::collections::BTreeMap;
use std::time::Instant;

use drakeflake_fleet::{
    Escalation, GuardAnswer, Health, NodeName, NodeStatus, Reach, Unhealthy, UnitName, UpkeepStep,
    health,
};

use super::{ChoreState, Upkeep, failed, joined};

impl Upkeep<'_> {
    /// Restarts the nodes of one group at once. A node that does not answer stops the group
    /// before any of it restarts.
    pub(super) fn restart(&mut self, group: &[NodeName]) {
        self.set(group, &ChoreState::Running);

        let reach = self.check(group);
        let before: BTreeMap<String, NodeStatus> = reach
            .into_iter()
            .filter_map(|(name, reach)| match reach {
                Reach::Online(status) => Some((name, *status)),
                Reach::Offline(_) | Reach::Failed(..) => None,
            })
            .collect();

        if self.run.is_cancelled() {
            self.set(group, &ChoreState::NotStarted);
            return;
        }

        if before.len() < group.len() {
            for name in group {
                let state = if before.contains_key(name.as_str()) {
                    ChoreState::NotStarted
                } else {
                    ChoreState::Failed(
                        "The node did not answer, so it was not restarted.".to_owned(),
                    )
                };

                self.states.insert(name.as_str().to_owned(), state);
            }

            self.tell();
            return;
        }

        self.run
            .console()
            .log(format!("Fleet: restarting {}.", joined(group)));

        let boots = self.start_restart(group);
        let back = self.wait_for_boot(group, &boots);
        self.wait_for_health(&back, &before);
    }

    /// The boot each restarted node leaves.
    fn start_restart(&mut self, group: &[NodeName]) -> BTreeMap<String, String> {
        let mut boots = BTreeMap::new();

        for (name, answer) in self.ask(group, UpkeepStep::Restart, None) {
            let state = match answer {
                GuardAnswer::Done(lines) => {
                    boots.insert(name.clone(), lines.last().cloned().unwrap_or_default());
                    ChoreState::ComingBack
                }
                GuardAnswer::Refused(why) => failed(why),
            };

            self.states.insert(name, state);
        }

        self.tell();
        boots
    }

    /// The nodes that run another boot than before.
    fn wait_for_boot(
        &mut self,
        group: &[NodeName],
        boots: &BTreeMap<String, String>,
    ) -> Vec<NodeName> {
        let restarted = group
            .iter()
            .filter(|name| boots.contains_key(name.as_str()))
            .cloned()
            .collect();

        let (back, away) = self.back_in_time(restarted, boots);

        if !self.run.is_cancelled() {
            self.set(
                &away,
                &ChoreState::Failed(format!(
                    "The node did not come back within {} minutes.",
                    self.patience.boot.as_secs() / 60
                )),
            );
        }

        back
    }

    /// Splits the nodes into those that run another boot than the one in `boots`, and the others.
    pub(super) fn back_in_time(
        &self,
        mut away: Vec<NodeName>,
        boots: &BTreeMap<String, String>,
    ) -> (Vec<NodeName>, Vec<NodeName>) {
        let mut back = Vec::new();
        let deadline = Instant::now() + self.patience.boot;

        while !away.is_empty() && Instant::now() < deadline && self.run.pause(self.patience.retry) {
            let answers = self.ask(&away, UpkeepStep::BootId, None);
            let (returned, still_away) = away.into_iter().partition(|name| {
                matches!(
                    answers.get(name.as_str()),
                    Some(GuardAnswer::Done(lines)) if lines.last() != boots.get(name.as_str())
                )
            });

            back.extend::<Vec<NodeName>>(returned);
            away = still_away;
        }

        (back, away)
    }

    /// A restarted node has to run its boot default, without units that failed since.
    fn wait_for_health(&mut self, back: &[NodeName], before: &BTreeMap<String, NodeStatus>) {
        let limit = self.run.session().fleet_settings().health_timeout();

        // As after a deploy with a reboot, for units that start late.
        let deadline = Instant::now() + limit.saturating_mul(2);
        let mut asked = back.to_vec();

        while !asked.is_empty() {
            let reach = self.check(&asked);

            if self.run.is_cancelled() {
                return;
            }

            let late = Instant::now() + self.patience.retry >= deadline;

            asked.retain(|name| {
                let name = name.as_str();
                let old = before.get(name);
                let reach = reach
                    .get(name)
                    .cloned()
                    .unwrap_or(Reach::Failed(Escalation::NotInvolved, None));

                let found = health(old, &reach, old.and_then(|old| old.profile.as_ref()));

                let state = match if late { found.settle() } else { found } {
                    Health::Pending(_) => return true,
                    Health::Healthy => ChoreState::Done(None),
                    Health::Unhealthy(reasons) => ChoreState::Failed(unhealthy(&reasons)),
                };

                self.states.insert(name.to_owned(), state);
                false
            });

            self.tell();

            if !asked.is_empty() && !self.run.pause(self.patience.retry) {
                return;
            }
        }
    }
}

fn unhealthy(reasons: &[Unhealthy]) -> String {
    let reasons: Vec<String> = reasons
        .iter()
        .map(|reason| match reason {
            Unhealthy::Offline => "it does not answer".to_owned(),
            Unhealthy::CheckFailed => "its status cannot be read".to_owned(),
            Unhealthy::OtherSystem(_) => "it runs another system than its boot default".to_owned(),
            Unhealthy::StateWorse(state) => format!("its state is {state}"),
            Unhealthy::NewFailedUnits(units) => format!(
                "failed units {}",
                units
                    .iter()
                    .map(UnitName::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        })
        .collect();

    format!("Not healthy after the restart: {}.", reasons.join(", "))
}
