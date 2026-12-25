//! What a configuration has to change for the modules it is evaluated with, in the words of nixpkgs.

use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{OptionName, render_attr_name};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Option {
        name: OptionName,
        files: Vec<String>,
        fix: Fix,
    },
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    Rename(OptionName),
    /// The new option takes another type, so the value has to be written again.
    Rewrite(OptionName),
    Remove,
    /// No module declares the option, and none says what became of it.
    Unknown,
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
        Err(FlakeError::Nix(summary)) => {
            let found = unknown_option(&summary)
                .map_or_else(|| failed_assertions(&summary), |notice| vec![notice]);

            return if found.is_empty() {
                Err(FlakeError::Nix(summary))
            } else {
                Ok(found)
            };
        }
        Err(error) => return Err(error),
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

fn option_problem(message: &str) -> Option<(Problem, &str)> {
    let (user, message) = match message.split_once(" profile: ") {
        Some((user, rest)) if rest.starts_with("The option ") => (Some(user), rest),
        _ => (None, message),
    };

    let named = |name: &str| in_profile(user, name);

    if let Some(rest) = message.strip_prefix("The option definition `") {
        let (name, rest) = rest.split_once("' in ")?;
        let (files, rest) = rest.split_once(" no longer has any effect")?;
        let advice = rest.split_once('\n').map_or("", |(_, advice)| advice);

        return Some((problem(named(name), files, Fix::Remove), advice.trim()));
    }

    let (name, rest) = message
        .strip_prefix("The option `")?
        .split_once("' defined in ")?;

    let (files, fix) = if let Some((files, to)) = rest.split_once(" has been renamed to `") {
        (files, Fix::Rename(named(to.split_once('\'')?.0)))
    } else {
        let (files, to) = rest.split_once(" has been changed to `")?;
        (files, Fix::Rewrite(named(to.split_once('\'')?.0)))
    };

    Some((problem(named(name), files, fix), ""))
}

fn in_profile(user: Option<&str>, name: &str) -> OptionName {
    user.map_or_else(
        || name.into(),
        |user| format!("home-manager.users.{}.{name}", render_attr_name(user)).into(),
    )
}

fn problem(name: OptionName, files: &str, fix: Fix) -> Problem {
    Problem::Option {
        name,
        files: files.split(" and `").map(file_of).collect(),
        fix,
    }
}

/// A module of a flake adds how it was imported, as in `/nix/store/…/module.nix, via option …`.
fn file_of(quoted: &str) -> String {
    let file = quoted.trim_matches(['`', '\'']);

    file.split_once(", via ")
        .map_or(file, |(file, _)| file)
        .to_owned()
}

/// Home Manager answers nothing at all while one of its assertions fails.
fn failed_assertions(summary: &str) -> Vec<Notice> {
    let list = summary
        .split_once("Failed assertions:\n- ")
        .map_or("", |(_, list)| list);

    list.split("\n- ")
        .filter(|text| !text.trim().is_empty())
        .map(|text| notice(text, true))
        .collect()
}

fn unknown_option(summary: &str) -> Option<Notice> {
    let (_, rest) = summary.split_once("The option `")?;
    let (name, rest) = rest.split_once("' does not exist")?;

    Some(Notice {
        problem: Problem::Option {
            name: name.into(),
            files: rest
                .lines()
                .filter_map(|line| line.trim().strip_prefix("- In `")?.split_once("':"))
                .map(|(file, _)| file_of(file))
                .collect(),
            fix: Fix::Unknown,
        },
        text: String::new(),
        blocks: true,
    })
}

#[cfg(test)]
mod tests;
