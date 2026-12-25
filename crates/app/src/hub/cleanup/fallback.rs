use std::ffi::OsString;
use std::path::{Path, PathBuf};

use drakeflake_closure::{Reach, Retention, generations_of, number};
use drakeflake_flake::SystemKind;

use super::super::argv::arg;
use super::super::operations::{Exclusive, Outcome};
use super::super::{find_program, find_root_program};
use super::{now, own_reach, reach};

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
            "nh is not installed. Old generations of the system and of your own profiles are deleted, with nix-env and nix-collect-garbage. Dev shells and build results stay, and the store is not optimised.",
        );

        let reach = reach(SystemKind::native());
        self.delete_and_collect(&env, &collector, &elevation.prefix(), (&reach, retention))
    }

    /// A user may delete the own generations and collect what nobody uses.
    pub(super) fn clean_home(&self, retention: Retention) -> Outcome {
        let (Some(env), Some(collector)) =
            (find_program("nix-env"), find_program("nix-collect-garbage"))
        else {
            self.console()
                .error("Cleaning up needs nix-env and nix-collect-garbage.");
            return Outcome::Failed;
        };

        self.delete_and_collect(&env, &collector, &[], (&own_reach(), retention))
    }

    fn delete_and_collect(
        &self,
        env: &Path,
        collector: &Path,
        root: &[OsString],
        (reach, retention): (&Reach, Retention),
    ) -> Outcome {
        let Some(dir) = self.work_dir() else {
            return Outcome::Failed;
        };

        let old = doomed(reach, retention, now());

        if old.is_empty() {
            self.console().log("No generation is old enough to delete.");
        }

        for (profile, ids) in &old {
            let prefix = if is_system(profile) { root } else { &[] };
            let outcome = self.stream_command(&delete_command(prefix, env, profile, ids), &dir);

            if outcome != Outcome::Succeeded {
                return outcome;
            }
        }

        let mut collect = root.to_vec();
        collect.push(arg(collector));
        self.stream_command(&collect, &dir)
    }
}

fn is_system(profile: &Path) -> bool {
    profile == Path::new(super::generations::PROFILES).join("system")
}

/// The generations to delete of each profile that has some.
pub(super) fn doomed(reach: &Reach, retention: Retention, now: u64) -> Vec<(PathBuf, Vec<u32>)> {
    let Reach::Profiles { profiles, spared } = reach else {
        return Vec::new();
    };

    profiles
        .iter()
        .map(|profile| {
            let links = generations_of(profile);

            let ids = retention
                .doomed(profile, &links, now)
                .into_iter()
                .filter(|link| !spared.contains(&link.target))
                .filter_map(number)
                .collect::<Vec<_>>();

            (profile.clone(), ids)
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect()
}

pub(in crate::hub) fn delete_command(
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
