use std::collections::BTreeMap;

use drakeflake_flake::lock::{InputKind, LockedInput, Pin};
use drakeflake_state::Commit;

use crate::repo::{Repo, is_branch};
use crate::route::{Facts, Follows};
use crate::tracked::{PullState, Tracked};

const NIXPKGS: &str = "nixpkgs";
const CHANNELS: [&str; 2] = ["https://channels.nixos.org/", "https://nixos.org/channels/"];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Source {
    repo: Repo,
    facts: Facts,
}

/// The GitHub inputs of a flake, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sources(BTreeMap<String, Source>);

impl Sources {
    /// `running` is the nixpkgs revision of the running system, when it runs this flake's host.
    #[must_use = "only reads the inputs"]
    pub fn new(inputs: &[LockedInput], running: Option<&Commit>) -> Self {
        let mut sources: BTreeMap<String, Source> = inputs
            .iter()
            .filter_map(|input| Some((input.name.clone(), source(input)?)))
            .collect();

        if let Some(name) = system_nixpkgs(&sources)
            && let Some(source) = sources.get_mut(&name)
        {
            source.facts.running = running.cloned();
        }

        Self(sources)
    }

    /// `None` when the input is gone or points to another repository now.
    #[must_use = "only looks the input up"]
    pub fn facts(&self, pull: &Tracked) -> Option<&Facts> {
        self.0
            .get(&pull.input)
            .filter(|source| source.repo.is(&pull.repo))
            .map(|source| &source.facts)
    }

    /// The inputs that lock `repo`. An input called `nixpkgs` comes first.
    #[must_use = "only looks the inputs up"]
    pub fn of_repo(&self, repo: &Repo) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .iter()
            .filter(|(_, locked)| locked.is(repo))
            .map(|(name, _)| name)
            .collect();

        names.sort_by_key(|name| *name != NIXPKGS);
        names
    }

    /// Whether an entry was last checked at `oldest` or before, or the flake moved on since.
    #[must_use = "only reads the entries"]
    pub fn any_due(&self, pulls: &[Tracked], oldest: i64) -> bool {
        pulls
            .iter()
            .filter(|pull| pull.state != PullState::Closed)
            .filter_map(|pull| Some((pull, self.facts(pull)?)))
            .any(|(pull, facts)| pull.checked_at <= oldest || pull.is_unchecked(facts))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Repo)> {
        self.0
            .iter()
            .map(|(name, source)| (name.as_str(), &source.repo))
    }
}

fn source(input: &LockedInput) -> Option<Source> {
    if input.kind.follows().is_some() {
        return None;
    }

    Some(Source {
        repo: Repo::from_web_url(input.web_url.as_deref()?)?,
        facts: Facts {
            follows: follows(input),
            locked: input.rev.as_deref().and_then(|rev| rev.parse().ok()),
            running: None,
        },
    })
}

fn follows(input: &LockedInput) -> Follows {
    if matches!(input.pin, Pin::Fixed(_)) {
        return Follows::Pinned;
    }

    if matches!(input.kind, InputKind::Tarball | InputKind::File) {
        return channel(&input.source).map_or(Follows::Pinned, Follows::Branch);
    }

    input
        .reference
        .clone()
        .map_or(Follows::DefaultBranch, Follows::Branch)
}

/// An address on `releases.nixos.org` names one release for good, so it has no channel.
fn channel(address: &str) -> Option<String> {
    CHANNELS
        .iter()
        .find_map(|host| address.strip_prefix(host))
        .and_then(|path| path.split('/').next())
        .filter(|name| is_branch(name))
        .map(str::to_owned)
}

/// The input the system is built from: `nixpkgs`, or the only one that locks nixpkgs.
fn system_nixpkgs(sources: &BTreeMap<String, Source>) -> Option<String> {
    let names: Vec<&String> = sources
        .iter()
        .filter(|(_, source)| source.repo.is(&Repo::nixpkgs()))
        .map(|(name, _)| name)
        .collect();

    match names.as_slice() {
        [only] => Some((*only).clone()),
        several => several
            .iter()
            .find(|name| **name == NIXPKGS)
            .map(|name| (*name).clone()),
    }
}

#[cfg(test)]
mod tests;
