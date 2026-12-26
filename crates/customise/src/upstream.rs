//! Another version of a package, from the repository nixpkgs takes it from.

use drakeflake_flake::{Nix, Target, UpstreamFacts, prefetch, store_size};
use drakeflake_state::{Commit, Repo, SourceChange, SourceRef, Tag, Upstream, Version};
use serde::Serialize;

use crate::error::SourceError;
use crate::versions::{TagPattern, loose_version};

/// The end of a version in nixpkgs that stands for a commit and not for a release.
const UNSTABLE: &str = "-unstable-";

/// Why the source of a package cannot be changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "attribute")]
pub enum SourceRefusal {
    /// Only a build tells the second hash. The attribute is named.
    SecondHash(String),
    NotGithub,
    /// Submodules or a changed archive, which a plain download does not repeat.
    Special,
}

/// The source nixpkgs builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentSource {
    pub repo: Repo,
    pub at: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedSource {
    pub change: SourceChange,
    pub bytes: Option<u64>,
}

impl PresentSource {
    /// `None` for a package that does not come from GitHub.
    #[must_use = "only reads the facts"]
    pub fn of(facts: &UpstreamFacts, version: &str) -> Option<Self> {
        let repo = format!("{}/{}", facts.owner.as_deref()?, facts.repo.as_deref()?);

        Some(Self {
            repo: repo.parse().ok()?,
            at: facts.at.clone()?,
            version: version.to_owned(),
        })
    }

    #[must_use = "only reads the tag"]
    pub fn pattern(&self) -> Option<TagPattern> {
        TagPattern::of(&self.at.parse().ok()?, &self.version)
    }

    /// What `typed` stands for, with its version.
    fn read(&self, typed: &str) -> Result<(SourceRef, Version), SourceError> {
        let typed = typed.trim();

        if let Ok(commit) = typed.parse::<Commit>() {
            let base = self
                .version
                .split_once(UNSTABLE)
                .map_or(self.version.as_str(), |(base, _)| base);

            let version = format!("{base}{UNSTABLE}{}", commit.short())
                .parse()
                .map_err(SourceError::Name)?;

            return Ok((SourceRef::Commit(commit), version));
        }

        let tag: Tag = typed.parse().map_err(SourceError::Name)?;
        let version = self
            .pattern()
            .and_then(|pattern| pattern.version(&tag))
            .or_else(|| loose_version(&tag))
            .ok_or_else(|| SourceError::NoVersion(tag.clone()))?;

        Ok((SourceRef::Tag(tag), version))
    }
}

#[must_use = "only reads the facts"]
pub fn refusal(facts: &UpstreamFacts, present: Option<&PresentSource>) -> Option<SourceRefusal> {
    let hashed = facts.hashed.first().cloned();

    hashed
        .map(SourceRefusal::SecondHash)
        .or_else(|| present.is_none().then_some(SourceRefusal::NotGithub))
        .or_else(|| (!facts.plain).then_some(SourceRefusal::Special))
}

/// Downloads the source of a tag or a commit. Its hash comes from Nix alone.
pub fn fetch_source(
    nix: &Nix,
    target: &Target,
    present: &PresentSource,
    typed: &str,
) -> Result<FetchedSource, SourceError> {
    let (at, version) = present.read(typed)?;
    let from = Upstream::Github {
        repo: present.repo.clone(),
        at,
    };

    let answer = prefetch(nix, target, &from.archive()).map_err(SourceError::Fetch)?;

    Ok(FetchedSource {
        bytes: store_size(nix, target, &answer.store_path),
        change: SourceChange {
            version,
            from,
            hash: answer.hash.parse().map_err(SourceError::Name)?,
        },
    })
}

#[cfg(test)]
mod tests;
