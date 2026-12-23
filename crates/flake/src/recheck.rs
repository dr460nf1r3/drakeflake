//! A skip list of an older flake only hints at what fails, so each of its names is tried again alone.

use drakeflake_render::render_string;
use serde_json::{Map, Value};

use crate::error::FlakeError;
use crate::expr::RECHECK;
use crate::nix::Nix;
use crate::parallel::par_map;
use crate::pool::eval_jobs;
use crate::shard::{EvalJob, Shard, Skips, eval_with_retries, merge_shards};
use crate::tree::OptionSource;

struct Repaired {
    values: Map<String, Value>,
    skipped: Vec<String>,
}

/// Returns what the names that work again add. Only the names that still fail stay in the list.
pub fn recheck(
    nix: &Nix,
    job: EvalJob<'_>,
    tree: &OptionSource,
    names: &[String],
    skips: &mut Skips<'_>,
) -> Result<Map<String, Value>, FlakeError> {
    let workers = nix.child().workers(names.len());
    let items = names.iter().zip(workers).collect();

    let results = par_map(items, eval_jobs(), |_, (name, worker)| {
        try_again(&worker, job, tree, name, names)
    });

    let mut values = Map::new();

    for (name, result) in names.iter().zip(results) {
        let Some(repaired) = result? else {
            continue;
        };

        skips.list.retain(|entry| entry != name);
        values.extend(repaired.values);

        for entry in repaired.skipped {
            if !skips.list.contains(&entry) {
                skips.list.push(entry);
            }
        }
    }

    log::info!(
        "checked {} skipped {} again, {} still fail",
        names.len(),
        job.what,
        skips.list.len()
    );
    Ok(values)
}

/// `name` itself is in the skip list, so an evaluation that fails at it ends there and is not retried.
fn try_again(
    nix: &Nix,
    job: EvalJob<'_>,
    tree: &OptionSource,
    name: &str,
    names: &[String],
) -> Result<Option<Repaired>, FlakeError> {
    let template = tree.specialise(RECHECK, &[("__NAME__", &render_string(name))])?;
    let job = EvalJob {
        template: &template,
        ..job
    };

    let mut skip = names.to_vec();

    match eval_with_retries(nix, job, &Shard::single(), &mut skip, &|_| {}) {
        Ok(output) => Ok(Some(Repaired {
            values: merge_shards(&[output], job.output)?,
            skipped: skip.split_off(names.len()),
        })),
        Err(error) if error.is_cancelled() => Err(error),
        Err(error) => {
            log::debug!("{name} still fails: {error}");
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests;
