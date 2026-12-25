mod checks;
#[cfg(test)]
mod tests;

use drakeflake_fleet::{Cut, NodeProgress, NotComparable, Review, apply_runs};
use serde_json::{Value, json};

use self::checks::checks_json;
pub(in crate::models) use self::checks::{changes_json, finding_json};
use super::deploy::{Sheet, commands, outcome_word};
use super::{FleetModel, Phase};
use crate::hub::fleet;
use crate::hub::fleet::{NodeStates, ReviewRequest, Reviewed, UnitList};

/// The last **Review Changes** of the deploy sheet. Kept until the sheet clears it or a load resets.
#[derive(Debug, Default)]
pub(super) struct ShownReview {
    running: bool,
    /// The commands of the plan the review was made for, so the sheet sees when it no longer fits.
    command: String,
    progress: NodeStates,
    found: Option<Reviewed>,
}

impl FleetModel {
    /// Returns why nothing started, or an empty text.
    pub(super) fn start_review(&mut self, sheet: &Sheet<'_>, units: UnitList) -> String {
        if self.deploying || self.review.running {
            return String::new();
        }

        // Rows kept over a reload can name nodes the flake no longer has.
        if self.phase != Phase::Ready {
            return "The hive is being read. Review once the node list is ready.".to_owned();
        }

        let request = match self.request(sheet) {
            Ok(request) => request,
            Err(refusal) => return refusal,
        };

        let runs = apply_runs(&request.nodes, &request.options).unwrap_or_default();

        let hive_on_node = self
            .nodes
            .iter()
            .filter(|node| node.build_on_target)
            .map(|node| node.name.clone())
            .collect();

        let review = ReviewRequest {
            deploy: request,
            hive_on_node,
            units,
        };

        match fleet::review_deploy(&self.hub, review) {
            Ok(()) => {
                self.review = ShownReview {
                    running: true,
                    command: commands(&runs),
                    ..ShownReview::default()
                };
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn cancel_running_review(&self) {
        if self.review.running {
            log::info!("cancelling the fleet review");
            self.hub.cancel_apply();
        }
    }

    pub(super) fn drop_review(&mut self) {
        if !self.review.running {
            self.review = ShownReview::default();
            self.state_changed();
        }
    }

    pub(super) fn take_review_progress(&mut self, states: NodeStates) {
        self.review.progress = states;
    }

    pub(super) fn take_reviewed(&mut self, found: Reviewed) {
        self.review.running = false;
        self.review.found = Some(found);
    }

    pub(super) fn review_json(&self) -> Value {
        let shown = &self.review;
        let building = || {
            shown
                .progress
                .iter()
                .map(
                    |(name, state)| json!({ "name": name, "result": "", "progress": state.word() }),
                )
                .collect::<Vec<Value>>()
        };

        let nodes = shown.found.as_ref().map_or_else(building, |found| {
            found
                .nodes
                .iter()
                .map(|(name, review)| {
                    let checks = checks_json(found.checks.get(name));
                    node_json(name, review, shown.progress.get(name), &checks)
                })
                .collect()
        });

        json!({
            "running": shown.running,
            "command": shown.command,
            "outcome": shown.found.as_ref().map_or("", |found| outcome_word(found.outcome)),
            "nodes": nodes,
        })
    }
}

/// Lines and messages come from nix and colmena, so QML shows them as plain text.
fn node_json(
    name: &str,
    review: &Review,
    progress: Option<&NodeProgress>,
    checks: &Value,
) -> Value {
    let build_error = match progress {
        Some(NodeProgress::Failed(Some(error))) => error.as_str(),
        Some(_) | None => "",
    };

    let (result, lines, cut, reason, detail): (&str, &[String], Cut, &str, &str) = match review {
        Review::Same => ("same", &[], Cut::Whole, "", ""),
        Review::Changes { lines, cut } if lines.is_empty() => ("small_changes", &[], *cut, "", ""),
        Review::Changes { lines, cut } => ("changes", lines, *cut, "", ""),
        Review::NotComparable(why) => {
            let detail = match why {
                NotComparable::Nix(line) | NotComparable::BuiltElsewhere(Some(line)) => {
                    line.as_str()
                }
                NotComparable::RunningUnknown
                | NotComparable::RunningElsewhere
                | NotComparable::BuiltElsewhere(None)
                | NotComparable::BuiltMissing => "",
            };

            ("not_comparable", &[], Cut::Whole, why.word(), detail)
        }
        Review::BuildFailed => ("build_failed", &[], Cut::Whole, "", build_error),
        Review::NotBuilt => ("not_built", &[], Cut::Whole, "", ""),
    };

    json!({
        "name": name,
        "result": result,
        "progress": progress.map_or("", NodeProgress::word),
        "lines": lines,
        "cut": cut == Cut::AtLimit,
        "reason": reason,
        "detail": detail,
        "checks": checks,
    })
}
