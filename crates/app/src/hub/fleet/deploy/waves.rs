//! The waves of a deploy. A wave starts only when every node of the one before is healthy.

use drakeflake_fleet::{Colmena, Health, NodeName, NodeProgress, Skipped};

use super::after::{HealthReport, Ran};
use super::before::Before;
use super::timer::Timers;
use super::{Applied, Deploy, Report, with_others};
use crate::hub::fleet::FleetMsg;
use crate::hub::operations::{Exclusive, Outcome};

impl Exclusive {
    pub(super) fn deploy_waves(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        before: &Before,
        report: &Report,
    ) -> (Applied, HealthReport) {
        let mut all = Applied::waiting(deploy.nodes);
        let mut stop = None;
        let mut health = HealthReport {
            unrecorded: before.unrecorded.clone(),
            ..HealthReport::default()
        };

        for runs in deploy.runs.chunk_by(|left, right| left.wave == right.wave) {
            let nodes: Vec<NodeName> = runs.iter().flat_map(|run| run.nodes.clone()).collect();

            if self.is_cancelled() && stop.is_none() {
                stop = Some(Skipped::Cancelled);
            }

            if let Some(why) = stop {
                all.skip(&nodes, why);
                all.outcome = match why {
                    Skipped::Cancelled => Outcome::Cancelled,
                    Skipped::EarlierRunFailed | Skipped::UnhealthyWave | Skipped::NotActivated => {
                        Outcome::Failed
                    }
                };
                report(FleetMsg::Progress(all.states.clone()));
                continue;
            }

            let wave = Deploy {
                nodes: &nodes,
                runs,
                ..*deploy
            };

            let (ran, found) =
                self.deploy_wave(colmena, &wave, before, &with_others(report, &all.states));

            stop = match ran.outcome {
                Outcome::Succeeded => {
                    (!all_healthy(&wave, &ran, &found)).then_some(Skipped::UnhealthyWave)
                }
                Outcome::Failed => Some(Skipped::EarlierRunFailed),
                Outcome::Cancelled => Some(Skipped::Cancelled),
            };

            all.outcome = ran.outcome;
            all.states.extend(ran.states);
            all.untouched.extend(ran.untouched);
            health.nodes.extend(found.nodes);
        }

        self.tell_stopped(&all, stop);
        (all, health)
    }

    fn deploy_wave(
        &self,
        colmena: &Colmena,
        wave: &Deploy<'_>,
        before: &Before,
        report: &Report,
    ) -> (Applied, HealthReport) {
        let mut applied = self.apply(colmena, wave, report);
        let timers = Timers::start(self, colmena, wave, &mut applied, report);
        let ran = Ran {
            before,
            applied: &applied,
        };

        let health = self.check_after(colmena, wave, &ran, report);
        timers.settle(&health, &mut applied);

        (applied, health)
    }

    fn tell_stopped(&self, all: &Applied, stop: Option<Skipped>) {
        let skipped: Vec<&str> = all
            .states
            .iter()
            .filter(|(_, state)| stop.is_some_and(|why| **state == NodeProgress::NotStarted(why)))
            .map(|(name, _)| name.as_str())
            .collect();

        if stop == Some(Skipped::UnhealthyWave) && !skipped.is_empty() {
            self.console().error(format!(
                "Fleet: the deploy stopped, because a node of the last wave is not healthy. Not started: {}.",
                skipped.join(", ")
            ));
        }
    }
}

/// A node whose check ended without a verdict stops the deploy too.
fn all_healthy(wave: &Deploy<'_>, ran: &Applied, found: &HealthReport) -> bool {
    let (checked, _) = wave.to_check(ran);

    checked
        .iter()
        .all(|name| found.nodes.get(name) == Some(&Health::Healthy))
}
