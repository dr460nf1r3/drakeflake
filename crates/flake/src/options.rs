use std::path::Path;
use std::time::Instant;

use drakeflake_exec::SHORT_TIMEOUT;
use drakeflake_render::{OptionName, UserName, split_option_name};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{HOME_MANAGER_USERS, OPTIONS_DOC, SELECTED, SELECTION, SNAPSHOT, fill};
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::recheck::recheck;
use crate::shard::{
    Broken, EvalJob, Output, Shard, Skips, eval_merged, eval_with_retries, merge_shards,
};
use crate::tree::{OptionSource, prefix_keys};

/// A broken option restarts its shard's evaluation, so smaller shards make restarts cheaper.
const SNAPSHOT_SPLIT: usize = 4;

/// Which flake a skip list was made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipsOf {
    ThisFlake,
    AnOlderFlake,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WantedOption<'a> {
    #[serde(rename = "n")]
    name: &'a str,
    #[serde(rename = "l")]
    loc: Vec<String>,
}

impl<'a> WantedOption<'a> {
    pub const fn new(name: &'a str, loc: Vec<String>) -> Self {
        Self { name, loc }
    }
}

/// Which options to read again, as paths below the root of their tree.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Wanted {
    pub roots: Vec<Vec<String>>,
    pub groups: Vec<Group>,
}

/// Everything in a set of options but the names that are known.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Group {
    pub at: Vec<String>,
    pub known: Vec<String>,
}

pub fn home_manager_users(nix: &Nix, target: &Target) -> Result<Option<Vec<UserName>>, FlakeError> {
    let users: Option<Vec<UserName>> = target.eval_json(
        nix,
        &Query::new("home-manager users", SHORT_TIMEOUT).apply(HOME_MANAGER_USERS),
    )?;

    match &users {
        Some(users) => log::debug!("{}: home manager users: {}", target.host, users.join(", ")),
        None => log::debug!(
            "{}: home manager is not used as a NixOS module",
            target.host
        ),
    }

    Ok(users)
}

pub fn eval_options_doc(
    nix: &Nix,
    target: &Target,
    tree: &OptionSource,
    skips: &mut Skips<'_>,
) -> Result<String, FlakeError> {
    let installable = target.config_ref()?;
    let template = tree.specialise(OPTIONS_DOC, &[])?;
    let docs = eval_merged(
        nix,
        EvalJob {
            what: "option docs",
            installable: &installable,
            cwd: target.local_dir().as_deref(),
            template: &template,
            broken: Broken::Degrade,
            output: Output::Walker,
            split: 1,
            lock: None,
        },
        skips,
    )?;

    Ok(prefix_keys(docs, &tree.prefix()))
}

pub fn snapshot_values(
    nix: &Nix,
    target: &Target,
    tree: &OptionSource,
    skips: &mut Skips<'_>,
    made_from: SkipsOf,
) -> Result<String, FlakeError> {
    let installable = target.config_ref()?;
    let template = tree.specialise(SNAPSHOT, &[])?;
    let known = skips.list.clone();
    let cwd = target.local_dir();

    let job = EvalJob {
        what: "option values",
        installable: &installable,
        cwd: cwd.as_deref(),
        template: &template,
        broken: Broken::Skip,
        output: Output::Walker,
        // Home Manager trees are small: more shards only add overhead.
        split: if *tree == OptionSource::System && known.is_empty() {
            SNAPSHOT_SPLIT
        } else {
            1
        },
        lock: None,
    };

    let mut values = eval_merged(nix, job, skips)?;

    if made_from == SkipsOf::AnOlderFlake && !known.is_empty() {
        values.extend(recheck(nix, job, tree, &known, skips)?);
    }

    Ok(prefix_keys(values, &tree.prefix()))
}

/// The docs of some options, as the flake would have them with another lock.
pub fn wanted_options_doc(
    nix: &Nix,
    target: &Target,
    tree: &OptionSource,
    wanted: &Wanted,
    lock: &Path,
) -> Result<String, FlakeError> {
    let installable = target.config_ref()?;
    let selection = fill(
        SELECTION,
        &[
            ("__OPTIONS__", &tree.options_expr()),
            ("__WANTED__", &json_arg(wanted)?),
        ],
    )?;

    let template = tree.specialise(OPTIONS_DOC, &[("__TREE__", &format!("({selection})"))])?;
    let cwd = target.local_dir();

    let job = EvalJob {
        what: "new options",
        installable: &installable,
        cwd: cwd.as_deref(),
        template: &template,
        broken: Broken::Degrade,
        output: Output::Walker,
        split: 1,
        lock: Some(lock),
    };

    let output = eval_with_retries(nix, job, &Shard::single(), &mut Vec::new(), &|entry| {
        log::debug!("new options: skipping {entry}");
    })?;

    Ok(prefix_keys(
        merge_shards(&[output], Output::Walker)?,
        &tree.prefix(),
    ))
}

fn relative_wanted<'a>(tree: &OptionSource, names: &'a [OptionName]) -> Vec<WantedOption<'a>> {
    let prefix = split_option_name(tree.prefix().trim_end_matches('.'));

    names
        .iter()
        .map(|name| {
            let loc = split_option_name(name.as_str());
            let relative = if prefix.iter().all(String::is_empty) {
                loc
            } else {
                loc.strip_prefix(prefix.as_slice())
                    .map_or_else(Vec::new, <[String]>::to_vec)
            };

            WantedOption::new(name.as_str(), relative)
        })
        .collect()
}

pub fn selected_values(
    nix: &Nix,
    target: &Target,
    tree: &OptionSource,
    names: &[OptionName],
) -> Result<String, FlakeError> {
    let wanted = relative_wanted(tree, names);
    let wanted_json = json_arg(&wanted)?;
    let template = tree.specialise(SELECTED, &[("__NAMES__", &wanted_json)])?;

    let started = Instant::now();
    let (values, skipped) = run_selected(nix, target, &template)?;

    log::info!(
        "evaluated {} of {} selected option values in {:.1}s ({skipped} skipped)",
        values.len(),
        names.len(),
        started.elapsed().as_secs_f32(),
    );
    Ok(prefix_keys(values, &tree.prefix()))
}

fn run_selected(
    nix: &Nix,
    target: &Target,
    template: &str,
) -> Result<(Map<String, Value>, usize), FlakeError> {
    let installable = target.config_ref()?;
    let mut skip = Vec::new();
    let output = eval_with_retries(
        nix,
        EvalJob {
            what: "selected option values",
            installable: &installable,
            cwd: target.local_dir().as_deref(),
            template,
            broken: Broken::Skip,
            output: Output::Flat,
            split: 1,
            lock: None,
        },
        &Shard::single(),
        &mut skip,
        &|entry| log::debug!("selected values: skipping {entry}"),
    )?;

    Ok((merge_shards(&[output], Output::Flat)?, skip.len()))
}

#[cfg(test)]
mod tests;
