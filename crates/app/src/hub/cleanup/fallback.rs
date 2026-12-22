use std::cmp::Reverse;
use std::ffi::OsString;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::super::argv::arg;
use super::super::find_root_program;
use super::super::generations::{self, Generation};
use super::super::operations::{Exclusive, Outcome};
use super::Retention;

pub(super) const DAY: u64 = 24 * 60 * 60;

impl Exclusive {
    pub(super) fn clean_without_nh(
        &self,
        elevation: &drakeflake_file::Elevation,
        retention: Retention,
    ) -> Outcome {
        let (env, collector) = match (
            find_root_program("nix-env"),
            find_root_program("nix-collect-garbage"),
        ) {
            (Ok(env), Ok(collector)) => (env, collector),
            (Err(error), _) | (_, Err(error)) => {
                self.console().error(error.to_string());
                return Outcome::Failed;
            }
        };

        self.console().warn(
            "nh is not installed. Only old system generations are deleted, with nix-env and nix-collect-garbage, and the store is not optimised.".to_owned(),
        );
        let Some(dir) = self.work_dir() else {
            return Outcome::Failed;
        };

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |age| age.as_secs());

        let profiles = Path::new(generations::PROFILES);
        let ids = doomed(&generations::list_generations(profiles), retention, now);

        if ids.is_empty() {
            self.console()
                .log("No system generation is old enough to delete.".to_owned());
        } else {
            let outcome = self.stream_command(
                &delete_command(&elevation.prefix(), &env, &profiles.join("system"), &ids),
                &dir,
            );

            if outcome != Outcome::Succeeded {
                return outcome;
            }
        }

        let mut collect = elevation.prefix();
        collect.push(arg(&collector));
        self.stream_command(&collect, &dir)
    }
}

pub(super) fn doomed(
    generations: &[Generation],
    Retention { keep, days }: Retention,
    now: u64,
) -> Vec<u32> {
    let cutoff = now.saturating_sub(u64::from(days).saturating_mul(DAY));
    let mut newest_first: Vec<&Generation> = generations.iter().collect();
    newest_first.sort_by_key(|generation| Reverse(generation.id));

    newest_first
        .into_iter()
        .skip(usize::try_from(keep.max(1)).unwrap_or(usize::MAX))
        .filter(|generation| !(generation.current || generation.running || generation.booted))
        .filter(|generation| generation.date.is_some_and(|date| date < cutoff))
        .map(|generation| generation.id)
        .collect()
}

pub(super) fn delete_command(
    prefix: &[OsString],
    env: &Path,
    profile: &Path,
    ids: &[u32],
) -> Vec<OsString> {
    let mut command = prefix.to_vec();
    command.extend([
        arg(env),
        arg("--profile"),
        arg(profile),
        arg("--delete-generations"),
    ]);
    command.extend(ids.iter().map(|id| arg(id.to_string())));
    command
}
