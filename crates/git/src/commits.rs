use crate::checkout::Distance;
use crate::repository::Repository;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub hash: String,
    pub short: String,
    /// Seconds since the epoch.
    pub date: u64,
    pub subject: String,
}

/// Which commits to list. The newest come first, and a long list is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commits<'a> {
    /// Those that touched the folder.
    OfFolder,
    /// Those the upstream has and the checked out branch does not.
    Incoming,
    /// Those after this commit.
    Since(&'a str),
}

impl Repository<'_> {
    /// `None` outside of a repository, without an upstream, and for an unknown commit.
    #[must_use = "only lists commits"]
    pub fn commits(self, which: Commits<'_>) -> Option<Vec<Revision>> {
        let (most, range, folder) = match which {
            Commits::OfFolder => (200_u16, "HEAD".to_owned(), Some(".")),
            Commits::Incoming => (20_u16, "HEAD..@{upstream}".to_owned(), None),
            Commits::Since(commit) => (30_u16, format!("{commit}..HEAD"), None),
        };

        let most = format!("--max-count={most}");
        let args = [
            "log",
            "--no-show-signature",
            "--format=%H%x09%h%x09%ct%x09%s",
            &most,
            &range,
            "--",
        ];

        let log = self.ask(args.into_iter().chain(folder))?;
        Some(log.lines().filter_map(revision).collect())
    }

    /// The whole hash of the commit `name` stands for.
    #[must_use = "only looks up the commit"]
    pub fn commit(self, name: &str) -> Option<String> {
        let name = format!("{name}^{{commit}}");

        self.ask(["rev-parse", "--verify", "--quiet", &name])
            .map(|hash| hash.trim().to_owned())
            .filter(|hash| !hash.is_empty())
    }

    /// How far `commit` is from the checked out one.
    #[must_use = "only counts commits"]
    pub fn distance_of(self, commit: &str) -> Option<Distance> {
        let range = format!("{commit}...HEAD");
        let counts = self.ask(["rev-list", "--left-right", "--count", &range])?;
        let (ahead, behind) = counts.trim().split_once('\t')?;

        Some(Distance {
            ahead: ahead.parse().ok()?,
            behind: behind.parse().ok()?,
        })
    }
}

fn revision(line: &str) -> Option<Revision> {
    let mut fields = line.splitn(4, '\t');

    Some(Revision {
        hash: fields.next()?.to_owned(),
        short: fields.next()?.to_owned(),
        date: fields.next()?.parse().ok()?,
        subject: fields.next()?.to_owned(),
    })
}

#[cfg(test)]
mod tests;
