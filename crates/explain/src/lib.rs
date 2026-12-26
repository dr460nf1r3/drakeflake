//! What a failed run of Nix says, recognised by the exact wording of Nix, Lix and nixpkgs.

mod activation;
mod build;
mod cause;
mod clean;
mod evaluation;
mod message;
mod options;
mod packages;

pub use cause::{Cause, Refusal, UnitScope};
pub use clean::clean_line;
use message::Message;
pub use message::{Place, places};
pub use options::{Fix, Problem, option_problem, quoted_option};

/// More lines than this of a message nobody knows push the rest of the page away.
const UNKNOWN_LINES: usize = 12;

const UNKNOWN_LINE_CHARS: usize = 400;

/// `None` when the output holds no `error:` of its own.
#[must_use = "only reads the output"]
pub fn explain(output: &str) -> Option<Cause> {
    let lines: Vec<String> = output.lines().map(clean_line).collect();

    activation::recognise(&lines).or_else(|| {
        let messages = message::messages(&lines);

        // Only the first error is a cause, the ones after it often follow from it.
        let first = messages
            .iter()
            .find(|message| !build::is_consequence(message))?;

        Some(recognise(first).unwrap_or_else(|| unknown(first)))
    })
}

fn recognise(message: &Message<'_>) -> Option<Cause> {
    packages::recognise(message)
        .or_else(|| evaluation::recognise(message))
        .or_else(|| build::recognise(message))
}

fn unknown(message: &Message<'_>) -> Cause {
    let lines = message
        .lines()
        .take(UNKNOWN_LINES)
        .map(|line| line.chars().take(UNKNOWN_LINE_CHARS).collect())
        .collect();

    Cause::Unknown { lines }
}

#[cfg(test)]
mod tests;
