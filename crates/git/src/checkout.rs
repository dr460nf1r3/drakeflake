//! How the checked out branch relates to the branch it follows on the git remote.

use std::path::Path;
use std::time::SystemTime;

use crate::error::RepositoryError;
use crate::repository::Repository;

const DETACHED: &str = "(detached)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    pub head: Head,
    /// Files with uncommitted changes in the whole repository.
    pub changed: usize,
    pub fetched: Option<SystemTime>,
    /// Where the asked folder is inside of the repository. Empty at its top.
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    Detached,
    Branch {
        name: String,
        upstream: Option<Upstream>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    pub name: String,
    /// `None` before the first fetch of the upstream branch.
    pub distance: Option<Distance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distance {
    pub ahead: usize,
    pub behind: usize,
}

impl Repository<'_> {
    pub fn checkout(self) -> Result<Checkout, RepositoryError> {
        let place = self.read([
            "rev-parse",
            "--is-inside-work-tree",
            "--show-prefix",
            "--git-path",
            "FETCH_HEAD",
        ])?;

        let place = self.inside_work_tree(place)?;
        let mut lines = place.stdout().lines().skip(1);
        let folder = lines.next().unwrap_or_default().trim_end_matches('/');
        let fetched = lines
            .next()
            .and_then(|file| last_fetch(&self.dir.join(file)));

        let status = self.read([
            "status",
            "--porcelain=v2",
            "--branch",
            "--ahead-behind",
            "--untracked-files=normal",
        ])?;

        if !status.success() {
            return Err(RepositoryError::Git(status));
        }

        let (head, changed) = parse_status(status.stdout());

        Ok(Checkout {
            head,
            changed,
            fetched,
            folder: folder.to_owned(),
        })
    }
}

/// Git empties the file when a fetch fails.
fn last_fetch(file: &Path) -> Option<SystemTime> {
    let found = file.metadata().ok()?;

    if found.len() == 0 {
        return None;
    }

    found.modified().ok()
}

fn parse_status(text: &str) -> (Head, usize) {
    let mut branch = None;
    let mut upstream = None;
    let mut distance = None;
    let mut changed = 0;

    for line in text.lines() {
        match line.strip_prefix("# ").map(|header| header.split_once(' ')) {
            None => changed += 1,
            Some(Some(("branch.head", name))) => {
                branch = Some(name).filter(|name| *name != DETACHED);
            }
            Some(Some(("branch.upstream", name))) => upstream = Some(name),
            Some(Some(("branch.ab", counts))) => distance = parse_distance(counts),
            Some(_) => {}
        }
    }

    let head = branch.map_or(Head::Detached, |name| Head::Branch {
        name: name.to_owned(),
        upstream: upstream.map(|followed| Upstream {
            name: followed.to_owned(),
            distance,
        }),
    });

    (head, changed)
}

fn parse_distance(counts: &str) -> Option<Distance> {
    let (ahead, behind) = counts.split_once(' ')?;

    Some(Distance {
        ahead: ahead.strip_prefix('+')?.parse().ok()?,
        behind: behind.strip_prefix('-')?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests;
