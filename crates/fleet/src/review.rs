//! What a deploy would change on a node, from `nix store diff-closures` of the running and the built system.

mod remote;

use core::time::Duration;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use drakeflake_units::Cut;
pub use remote::RemoteDiff;

use crate::checks::StorePath;
use crate::status::clean;
use crate::summary::failure_summary;

/// Lines kept of one node. A large upgrade lists thousands of packages.
pub const MAX_CHANGE_LINES: usize = 400;
const DIFF_TIMEOUT: Duration = Duration::from_mins(2);
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
pub const NIX_FEATURES: [&str; 2] = ["--extra-experimental-features", "nix-command"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Review {
    /// The node already runs the built system.
    Same,
    /// The lines of `diff-closures`. It leaves out a package whose version stays and whose size
    /// hardly changes, so no lines does not mean the same system.
    Changes {
        lines: Vec<String>,
        cut: Cut,
    },
    NotComparable(NotComparable),
    BuildFailed,
    /// The build did not run, because an earlier run failed or the review was cancelled.
    NotBuilt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotComparable {
    /// The node was not read, so its running system is unknown.
    RunningUnknown,
    /// The running system is not in the store of this machine.
    RunningElsewhere,
    /// The node built the system itself. Holds why the comparison on the node failed, once it was tried.
    BuiltElsewhere(Option<String>),
    /// The system was built here, yet its path is not in the store of this machine.
    BuiltMissing,
    /// `nix store diff-closures` failed, with its last line.
    Nix(String),
}

/// Where the build of a node ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltOn {
    ThisMachine,
    Node,
}

/// The two systems of one node and how to find a path in the local store.
pub struct Systems<'a> {
    pub running: Option<&'a StorePath>,
    pub built: &'a StorePath,
    pub built_on: BuiltOn,
    pub here: &'a dyn Fn(&StorePath) -> bool,
}

impl NotComparable {
    #[must_use = "only names the reason"]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::RunningUnknown => "running_unknown",
            Self::RunningElsewhere => "running_elsewhere",
            Self::BuiltElsewhere(_) => "built_elsewhere",
            Self::BuiltMissing => "built_missing",
            Self::Nix(_) => "nix_failed",
        }
    }
}

/// Compares the running and the built system of a node that built here.
#[must_use = "only reads the systems"]
pub fn review(context: &Context, flake_dir: &Path, systems: &Systems<'_>) -> Review {
    let running = match comparable(systems) {
        Ok(Some(running)) => running,
        Ok(None) => return Review::Same,
        Err(why) => return Review::NotComparable(why),
    };

    let invocation = Invocation::new("nix", diff_args(running, systems.built), DIFF_TIMEOUT)
        .cwd(Some(flake_dir))
        .max_output(MAX_OUTPUT);

    match context.run(invocation) {
        Ok(captured) if captured.success() => {
            let (lines, cut) = changes_of(captured.stdout().lines());
            Review::Changes { lines, cut }
        }
        Ok(captured) => Review::NotComparable(NotComparable::Nix(nix_cause(captured.stderr()))),
        Err(error) => Review::NotComparable(NotComparable::Nix(error.to_string())),
    }
}

/// The running system to compare with, or `None` when the node already runs the built one.
fn comparable<'a>(systems: &Systems<'a>) -> Result<Option<&'a StorePath>, NotComparable> {
    let running = systems.running.ok_or(NotComparable::RunningUnknown)?;

    if running == systems.built {
        return Ok(None);
    }

    if !(systems.here)(systems.built) {
        return Err(match systems.built_on {
            BuiltOn::Node => NotComparable::BuiltElsewhere(None),
            BuiltOn::ThisMachine => NotComparable::BuiltMissing,
        });
    }

    if !(systems.here)(running) {
        return Err(NotComparable::RunningElsewhere);
    }

    Ok(Some(running))
}

#[must_use = "only builds the argv"]
pub fn diff_args(running: &StorePath, built: &StorePath) -> Vec<String> {
    NIX_FEATURES
        .iter()
        .map(|word| (*word).to_owned())
        .chain(["store".to_owned(), "diff-closures".to_owned()])
        .chain([running.to_string(), built.to_string()])
        .collect()
}

/// The lines as plain text, cut at `MAX_CHANGE_LINES`.
#[must_use = "only reads the output"]
pub fn changes_of<'a>(output: impl IntoIterator<Item = &'a str>) -> (Vec<String>, Cut) {
    let mut lines = output.into_iter().filter_map(clean);
    let kept: Vec<String> = lines.by_ref().take(MAX_CHANGE_LINES).collect();
    let cut = if lines.next().is_some() {
        Cut::AtLimit
    } else {
        Cut::Whole
    };

    (kept, cut)
}

fn nix_cause(stderr: &str) -> String {
    let summary = failure_summary(stderr);

    if summary.is_empty() {
        "nix store diff-closures failed.".to_owned()
    } else {
        summary
    }
}

#[cfg(test)]
mod tests;
