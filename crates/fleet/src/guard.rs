//! The safety timer of a deploy: a node goes back to its previous system by itself unless it is
//! told over a new connection to keep the new one.

use core::time::Duration;
use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_exec::{Context, LineSink};

use crate::checks::{NodeName, StorePath, selector};
use crate::colmena::Colmena;
use crate::exec::{Collected, Exec, FAILED, SUCCEEDED, exec_args, node_lines};
use crate::quote::remote_command;
use crate::status::{clean, labelled};

const GUARD_SCRIPT: &str = include_str!("script/guard.sh");
/// `$0` of the script, which `sh -c` needs before the arguments.
const SCRIPT_NAME: &str = "drakeflake";
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
/// `nix-collect-garbage` prints one such line per store path.
const PER_PATH: &str = "deleting '";
/// The limit of the script for the boot loader of a system that stays.
const KEEP_LIMIT: Duration = Duration::from_secs(150);
const SSH_LIMIT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardStep<'a> {
    Start {
        system: &'a StorePath,
        /// Counted from the end of the activation.
        wait: Duration,
    },
    /// Ends when the activation did, so its success also proves that a new connection works.
    Await(Duration),
    Keep,
    Back(Duration),
}

#[derive(Debug, Clone, Copy)]
pub struct GuardRequest<'a> {
    pub flake_dir: &'a Path,
    pub nodes: &'a [NodeName],
    pub ssh_config: Option<&'a Path>,
}

/// What one node said to a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardAnswer {
    Done(Vec<String>),
    /// Holds the last line, which is ssh's for a node that did not answer.
    Refused(Option<String>),
}

/// A script of this crate, its arguments and how long it may run on the nodes.
pub struct NodeScript<'a> {
    pub text: &'a str,
    pub words: &'a [String],
    pub limit: Duration,
    /// Gets each line while the script runs.
    pub output: Option<&'a LineSink>,
}

impl GuardStep<'_> {
    const fn limit(self) -> Duration {
        match self {
            Self::Start { system: _, wait: _ } => SSH_LIMIT,
            Self::Await(limit) | Self::Back(limit) => limit.saturating_add(SSH_LIMIT),
            Self::Keep => KEEP_LIMIT,
        }
    }

    fn words(self) -> [String; 3] {
        let seconds = |time: Duration| time.as_secs().to_string();
        let step =
            |name: &str, system: &str, time: String| [name.to_owned(), system.to_owned(), time];

        match self {
            Self::Start { system, wait } => step("start", system.as_str(), seconds(wait)),
            Self::Await(limit) => step("await", "", seconds(limit)),
            Self::Keep => step("keep", "", String::new()),
            Self::Back(limit) => step("back", "", seconds(limit)),
        }
    }
}

impl Colmena {
    /// Runs one step on every node of `request` and gives the answer of each.
    #[must_use = "the answers say whether the step ran"]
    pub fn guard(
        &self,
        context: &Context,
        request: &GuardRequest<'_>,
        step: GuardStep<'_>,
    ) -> BTreeMap<String, GuardAnswer> {
        self.run_script(
            context,
            request,
            &NodeScript {
                text: GUARD_SCRIPT,
                words: &step.words(),
                limit: step.limit(),
                output: None,
            },
        )
    }

    pub(crate) fn run_script(
        &self,
        context: &Context,
        request: &GuardRequest<'_>,
        script: &NodeScript<'_>,
    ) -> BTreeMap<String, GuardAnswer> {
        let command = remote_command(
            ["sh", "-c", script.text, SCRIPT_NAME]
                .into_iter()
                .chain(script.words.iter().map(String::as_str)),
        );

        let args = exec_args(&selector(request.nodes), &command);
        let exec = Exec {
            flake_dir: request.flake_dir,
            timeout: script.limit,
            ssh_config: request.ssh_config,
            max_output: MAX_OUTPUT,
        };

        let collected = Collected::default();
        let sink = answers_and_output(collected.sink(), script.output.cloned());
        let ran = context.run(self.exec(&args, &exec).stderr_lines(sink));

        request
            .nodes
            .iter()
            .map(|name| {
                let answer = match &ran {
                    Ok(captured) => answer_of(name.as_str(), captured.stderr()),
                    // One node that hangs or prints too much must not take the answers of the others.
                    Err(error) => ended(name.as_str(), &collected.text())
                        .unwrap_or_else(|| GuardAnswer::Refused(Some(error.to_string()))),
                };

                (name.as_str().to_owned(), answer)
            })
            .collect()
    }
}

fn answers_and_output(answers: LineSink, output: Option<LineSink>) -> LineSink {
    LineSink::new(move |line| {
        if !labelled(line).is_some_and(|(_, text)| text.starts_with(PER_PATH)) {
            answers.send(line);
        }

        if let Some(output) = &output {
            output.send(line);
        }
    })
}

/// The answer of a node that colmena finished before the run was lost.
fn ended(node: &str, output: &str) -> Option<GuardAnswer> {
    node_lines(node, output.lines())
        .any(is_end)
        .then(|| answer_of(node, output))
}

fn is_end(line: &str) -> bool {
    line.trim() == SUCCEEDED || line.starts_with(FAILED)
}

/// Only colmena's own end line counts as success, since a cut run says nothing.
fn answer_of(node: &str, output: &str) -> GuardAnswer {
    let (ends, said): (Vec<&str>, Vec<&str>) = node_lines(node, output.lines())
        .filter(|line| !line.trim().is_empty())
        .partition(|line| is_end(line));

    if ends.iter().any(|line| line.trim() == SUCCEEDED) {
        GuardAnswer::Done(said.into_iter().filter_map(clean).collect())
    } else {
        GuardAnswer::Refused(said.last().and_then(|line| clean(line)))
    }
}

#[cfg(test)]
mod tests;
