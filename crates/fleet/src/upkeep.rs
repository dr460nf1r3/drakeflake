//! Maintenance of the nodes without a deploy: garbage collection and restarts.

use core::time::Duration;
use std::collections::BTreeMap;

use drakeflake_exec::{Context, LineSink};

use crate::colmena::Colmena;
use crate::guard::{GuardAnswer, GuardRequest, NodeScript};

const UPKEEP_SCRIPT: &str = include_str!("script/upkeep.sh");
const SSH_LIMIT: Duration = Duration::from_secs(30);
const COLLECT_LIMIT: Duration = Duration::from_hours(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpkeepStep {
    /// The last line names the boot, which changes with each restart.
    BootId,
    /// Generations of the last days stay.
    Collect { keep_days: u16 },
    /// Answers like [`Self::BootId`] and restarts the node two seconds later.
    Restart,
}

impl Colmena {
    /// Runs one step on every node of `request`. `output` gets each line while the step runs.
    #[must_use = "the answers say whether the step ran"]
    pub fn upkeep(
        &self,
        context: &Context,
        request: &GuardRequest<'_>,
        step: UpkeepStep,
        output: Option<&LineSink>,
    ) -> BTreeMap<String, GuardAnswer> {
        let (words, limit) = match step {
            UpkeepStep::BootId => (vec!["boot-id".to_owned()], SSH_LIMIT),
            UpkeepStep::Collect { keep_days } => (
                vec!["collect".to_owned(), keep_days.to_string()],
                COLLECT_LIMIT,
            ),
            UpkeepStep::Restart => (vec!["restart".to_owned()], SSH_LIMIT),
        };

        self.run_script(
            context,
            request,
            &NodeScript {
                text: UPKEEP_SCRIPT,
                words: &words,
                limit,
                output,
            },
        )
    }
}

/// How much `nix-collect-garbage` freed, in Nix's words, such as `812.40 MiB`.
#[must_use = "only reads the lines"]
pub fn freed(lines: &[String]) -> Option<&str> {
    let (_, size) = lines
        .iter()
        .rev()
        .find_map(|line| line.strip_suffix(" freed"))?
        .rsplit_once(", ")?;

    Some(size)
}

#[cfg(test)]
mod tests;
