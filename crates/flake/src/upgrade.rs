//! What a configuration has to change for the modules it is evaluated with, in the words of nixpkgs.

use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_explain::{Cause, Fix, Problem, explain, option_problem};
use serde::Deserialize;

use crate::command::parse_json;
use crate::error::FlakeError;
use crate::expr::UPGRADE;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::pool::with_eval_slot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub problem: Problem,
    pub text: String,
    /// The system does not build before this is changed.
    pub blocks: bool,
}

#[derive(Deserialize)]
struct Messages {
    warnings: Vec<String>,
    failed: Vec<String>,
}

/// `lock` takes the place of the lock of the flake. Nothing is written.
pub fn upgrade_notices(
    nix: &Nix,
    target: &Target,
    lock: Option<&Path>,
) -> Result<Vec<Notice>, FlakeError> {
    let system = target.installable("")?;
    let eval = ["eval", "--json", "--no-write-lock-file", system.as_str()];

    let args = eval
        .into_iter()
        .chain(["--apply", UPGRADE])
        .map(OsStr::new)
        .chain(
            lock.into_iter()
                .flat_map(|file| [OsStr::new("--reference-lock-file"), file.as_os_str()]),
        );

    let answer = with_eval_slot(nix, || target.run_nix(nix, args, LONG_TIMEOUT))?;

    let messages: Messages = match answer {
        Ok(stdout) => parse_json(&stdout, "upgrade messages")?,
        Err(error) => return error.output().and_then(notices_of).ok_or(error),
    };

    let failed = messages.failed.iter().map(|text| notice(text, true));
    let warnings = messages.warnings.iter().map(|text| notice(text, false));
    let mut notices: Vec<_> = failed.chain(warnings).collect();

    notices.sort_by_key(|notice| (!notice.blocks, notice.problem == Problem::Other));
    Ok(notices)
}

fn notice(message: &str, blocks: bool) -> Notice {
    let message = message.trim();

    let (problem, text) = option_problem(message).unwrap_or((Problem::Other, message));

    Notice {
        problem,
        text: text.to_owned(),
        blocks,
    }
}

/// Home Manager answers nothing at all while one of its assertions fails.
fn notices_of(output: &str) -> Option<Vec<Notice>> {
    let cause = explain(output)?;

    if let Cause::Assertion { failed } = &cause {
        return Some(failed.iter().map(|text| notice(text, true)).collect());
    }

    let Cause::UnknownOption { name, files } = cause else {
        return None;
    };

    Some(vec![Notice {
        problem: Problem::Option {
            name,
            files,
            fix: Fix::Unknown,
        },
        text: String::new(),
        blocks: true,
    }])
}

#[cfg(test)]
mod tests;
