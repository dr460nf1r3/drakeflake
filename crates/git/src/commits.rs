use crate::checkout::Distance;
use crate::repository::Repository;

const FORMAT: &str = "--format=%H%x09%h%x09%ct%x09%s";
const SHORT_HASH: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub hash: String,
    pub short: String,
    /// Seconds since the epoch.
    pub date: u64,
    pub subject: String,
}

impl Revision {
    /// A commit that was recorded, and that git no longer knows.
    #[must_use = "only names the commit"]
    pub fn unknown(hash: &str) -> Self {
        Self {
            hash: hash.to_owned(),
            short: hash.get(..SHORT_HASH).unwrap_or(hash).to_owned(),
            date: 0,
            subject: String::new(),
        }
    }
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
    /// Those of a span of time, in seconds since the epoch.
    Between(u64, u64),
    /// Those after a commit that changed one of the files, named from the top of the repository.
    Changing { since: &'a str, files: &'a [String] },
}

impl Repository<'_> {
    /// `None` outside of a repository, without an upstream, and for an unknown commit.
    #[must_use = "only lists commits"]
    pub fn commits(self, which: Commits<'_>) -> Option<Vec<Revision>> {
        let head = || "HEAD".to_owned();
        let after = |commit: &str| format!("{commit}..HEAD");

        let (most, range, paths) = match which {
            Commits::OfFolder => (200_u16, vec![head()], vec![".".to_owned()]),
            Commits::Incoming => (20_u16, vec!["HEAD..@{upstream}".to_owned()], Vec::new()),
            Commits::Since(commit) => (30_u16, vec![after(commit)], Vec::new()),
            Commits::Between(from, to) => {
                let span = [
                    format!("--since=@{from} +0000"),
                    format!("--until=@{to} +0000"),
                    head(),
                ];

                (30_u16, span.into(), Vec::new())
            }
            Commits::Changing { since, files } => {
                let paths = files.iter().map(|file| format!(":(top,literal){file}"));
                (30_u16, vec![after(since)], paths.collect())
            }
        };

        let args = ["log", "--no-show-signature", FORMAT]
            .into_iter()
            .map(str::to_owned)
            .chain([format!("--max-count={most}")])
            .chain(range)
            .chain(["--".to_owned()])
            .chain(paths);

        let log = self.ask(args)?;
        Some(log.lines().filter_map(revision).collect())
    }

    #[must_use = "only looks up the commit"]
    pub fn revision(self, commit: &str) -> Option<Revision> {
        let args = [
            "log",
            "--no-show-signature",
            FORMAT,
            "--max-count=1",
            commit,
            "--",
        ];

        revision(self.ask(args)?.lines().next()?)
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
