use core::time::Duration;

use drakeflake_exec::{Context, ExecError};
use drakeflake_flake::SystemKind;
use drakeflake_state::Commit;
use serde::Deserialize;

use crate::check::{Checked, Closed, check_all};
use crate::error::{GithubError, PullsError};
use crate::github::Github;
use crate::repo::{PullReference, Repo};
use crate::sources::Sources;
use crate::store::{Loaded, Store};
use crate::tracked::{Arrival, Tracked};

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SystemVersion {
    nixpkgs_revision: Option<String>,
}

/// The tracked pull requests of one flake, with what the flake locks now.
pub struct Board {
    store: Store,
    /// The flake's folder.
    flake: String,
    sources: Sources,
}

impl Board {
    /// `host` is the NixOS host of the flake, or `None` for another system.
    pub fn open(
        store: Store,
        flake: &str,
        host: Option<&str>,
        exec: &Context,
    ) -> Result<Self, PullsError> {
        let dir = drakeflake_flake::local_flake_dir(flake).ok_or(PullsError::NotLocal)?;
        let inputs = drakeflake_flake::lock::read_lock(&dir).map_err(PullsError::Lock)?;
        let running = host.and_then(|host| running_nixpkgs(host, exec));

        Ok(Self {
            store,
            flake: dir.to_string_lossy().into_owned(),
            sources: Sources::new(&inputs, running.as_ref()),
        })
    }

    #[must_use = "only lends the sources"]
    pub const fn sources(&self) -> &Sources {
        &self.sources
    }

    #[must_use = "the sources are the only result"]
    pub fn into_sources(self) -> Sources {
        self.sources
    }

    pub fn load(&self) -> Result<Loaded, PullsError> {
        self.store.load(&self.flake).map_err(PullsError::Store)
    }

    /// `chosen` is empty unless the user picked between inputs of the same repository.
    pub fn add(
        &self,
        github: Github<'_>,
        reference: PullReference,
        chosen: &str,
        now: i64,
    ) -> Result<(Checked, Vec<Tracked>), PullsError> {
        let (repo, number) = match reference {
            PullReference::Number(number) => (Repo::nixpkgs(), number),
            PullReference::Address(repo, number) => (repo, number),
        };

        let input = self.input_for(&repo, chosen)?;

        if self.load()?.pulls.iter().any(|pull| pull.is(&repo, number)) {
            return Err(PullsError::AlreadyTracked);
        }

        let mut entry = [Tracked::new(input, repo.clone(), number)];
        let mut checked = check_all(github, &mut entry, &self.sources, Closed::Skip, now);

        // Without an answer about the pull request itself there is nothing to show yet.
        if let Some(error) = checked.take_error_without_answer(&entry[0]) {
            return Err(PullsError::Github(error));
        }

        // A check that was cancelled late already knows enough to be stored.
        if github.is_cancelled() {
            let cancelled = ExecError::Cancelled(None);
            return Err(PullsError::Github(GithubError::Request(cancelled.into())));
        }

        let pulls = self.edit(|stored| {
            if !stored.iter().any(|pull| pull.is(&repo, number)) {
                stored.extend(entry);
            }
        })?;

        Ok((checked, pulls))
    }

    pub fn check(
        &self,
        github: Github<'_>,
        closed: Closed,
        now: i64,
    ) -> Result<(Checked, Vec<Tracked>), PullsError> {
        let mut pulls = self.load()?.pulls;
        let checked = check_all(github, &mut pulls, &self.sources, closed, now);

        let pulls = self
            .store
            .merge(&self.flake, pulls)
            .map_err(PullsError::Store)?;

        Ok((checked, pulls))
    }

    pub fn edit(&self, change: impl FnOnce(&mut Vec<Tracked>)) -> Result<Vec<Tracked>, PullsError> {
        self.store
            .update(&self.flake, change)
            .map_err(PullsError::Store)
    }

    /// What the next update brings and nobody was told about yet. Each is returned once, also
    /// across restarts.
    pub fn announce(&self) -> Result<Vec<Arrival>, PullsError> {
        let mut news = Vec::new();

        self.edit(|pulls| {
            for pull in pulls.iter_mut().filter(|pull| !pull.announced) {
                if let Some(arrival) = self.sources.facts(pull).and_then(|it| pull.arrival(it)) {
                    pull.announced = true;
                    news.push(arrival);
                }
            }
        })?;

        Ok(news)
    }

    fn input_for(&self, repo: &Repo, chosen: &str) -> Result<String, PullsError> {
        self.sources
            .of_repo(repo)
            .into_iter()
            .find(|name| chosen.is_empty() || *name == chosen)
            .map(str::to_owned)
            .ok_or_else(|| PullsError::NotAnInput(repo.clone()))
    }
}

/// What the system on this machine was built from, when it runs `host`.
fn running_nixpkgs(host: &str, exec: &Context) -> Option<Commit> {
    let is_here = SystemKind::native() == SystemKind::NixOs
        && drakeflake_flake::local_hostname(exec).is_some_and(|name| name == host);

    if !is_here {
        return None;
    }

    let answer = exec
        .probe("nixos-version", ["--json"], VERSION_TIMEOUT)
        .inspect_err(|error| log::debug!("no version of the running system: {error}"))
        .ok()?;

    serde_json::from_str::<SystemVersion>(answer.stdout())
        .ok()?
        .nixpkgs_revision?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests;
