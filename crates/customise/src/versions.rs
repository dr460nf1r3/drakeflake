//! The versions of a repository, read from its tags.

use drakeflake_exec::Context;
use drakeflake_request::references;
use drakeflake_state::{Repo, Tag, Version};
use serde::Serialize;

use crate::error::SourceError;

const TAGS: &str = "refs/tags/";
const MAX_VERSIONS: usize = 100;
const EARLY: [&str; 6] = ["alpha", "a", "beta", "b", "pre", "rc"];

/// How a project writes a version into a tag, taken from the tag nixpkgs builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagPattern {
    before: String,
    after: String,
    /// Stands for the dots of the version.
    separator: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaggedVersion {
    pub tag: Tag,
    pub version: Version,
}

/// In the order of age. Nothing after a number is older than a patch letter, as in `3.7` and `3.7c`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part<'a> {
    Early(&'a str),
    End,
    Letters(&'a str),
    Number(u64),
}

impl TagPattern {
    /// `None` when the tag does not hold the version.
    #[must_use = "only reads the tag"]
    pub fn of(tag: &Tag, version: &str) -> Option<Self> {
        if version.is_empty() {
            return None;
        }

        [".", "_", "-"].into_iter().find_map(|separator| {
            let (before, after) = tag.as_str().split_once(&version.replace('.', separator))?;

            Some(Self {
                before: before.to_owned(),
                after: after.to_owned(),
                separator,
            })
        })
    }

    #[must_use = "only reads the tag"]
    pub fn version(&self, tag: &Tag) -> Option<Version> {
        tag.as_str()
            .strip_prefix(&self.before)?
            .strip_suffix(&self.after)?
            .replace(self.separator, ".")
            .parse()
            .ok()
    }
}

/// The part of a tag that starts with a digit, for a project whose pattern is unknown.
#[must_use = "only reads the tag"]
pub fn loose_version(tag: &Tag) -> Option<Version> {
    let start = tag.as_str().find(|ch: char| ch.is_ascii_digit())?;
    tag.as_str().get(start..)?.parse().ok()
}

/// The tags with a version, the newest version first.
pub fn find_versions(
    exec: &Context,
    repo: &Repo,
    pattern: Option<&TagPattern>,
) -> Result<Vec<TaggedVersion>, SourceError> {
    let address = format!("https://github.com/{repo}");
    let found = references(exec, &address, [format!("{TAGS}*")]).map_err(SourceError::Tags)?;

    let mut versions: Vec<TaggedVersion> = found
        .iter()
        .filter_map(|reference| reference.name.strip_prefix(TAGS)?.parse::<Tag>().ok())
        .filter_map(|tag| {
            let version =
                pattern.map_or_else(|| loose_version(&tag), |pattern| pattern.version(&tag))?;

            Some(TaggedVersion { tag, version })
        })
        .collect();

    versions.sort_by(|left, right| parts(&right.version).cmp(&parts(&left.version)));
    versions.truncate(MAX_VERSIONS);

    if versions.is_empty() {
        Err(SourceError::NoVersions(repo.clone()))
    } else {
        Ok(versions)
    }
}

fn parts(version: &Version) -> Vec<Part<'_>> {
    let mut parts: Vec<Part<'_>> = version
        .as_str()
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .flat_map(|word| {
            word.as_bytes()
                .chunk_by(|left, right| left.is_ascii_digit() == right.is_ascii_digit())
                .filter_map(|run| core::str::from_utf8(run).ok())
        })
        .map(|run| {
            if run.starts_with(|ch: char| ch.is_ascii_digit()) {
                Part::Number(run.parse().unwrap_or(u64::MAX))
            } else if EARLY.contains(&run) {
                Part::Early(run)
            } else {
                Part::Letters(run)
            }
        })
        .collect();

    parts.push(Part::End);
    parts
}

#[cfg(test)]
mod tests;
