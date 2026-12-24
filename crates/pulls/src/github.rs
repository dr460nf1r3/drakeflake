use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};

use drakeflake_exec::{Context, Invocation};
use drakeflake_plan::{BadSource, Commit};
use serde::Deserialize;

use crate::error::GithubError;
use crate::login::Login;
use crate::repo::{Repo, is_branch};
use crate::tracked::PullState;

const TIMEOUT: Duration = Duration::from_secs(40);
const CURL_SECONDS: &str = "30";
const MAX_ANSWER: usize = 4 * 1024 * 1024;
const MAX_TITLE: usize = 200;
const HEADS: &str = "refs/heads/";
/// Written after the body, on a line of its own.
const TRAILER: &str =
    "\n%{http_code} %header{x-ratelimit-remaining} %header{x-ratelimit-reset} %header{retry-after}";

/// Reads pull requests, and nothing else.
#[derive(Debug, Clone, Copy)]
pub struct Github<'a> {
    exec: &'a Context,
    login: &'a Login,
}

/// What GitHub says about a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pull {
    pub title: String,
    pub state: PullState,
    pub base: String,
    pub default_branch: String,
}

#[derive(Deserialize)]
struct PullAnswer {
    title: String,
    state: String,
    #[serde(default)]
    merged: bool,
    merge_commit_sha: Option<String>,
    base: Base,
}

#[derive(Deserialize)]
struct Base {
    #[serde(rename = "ref")]
    reference: String,
    repo: BaseRepo,
}

#[derive(Deserialize)]
struct BaseRepo {
    default_branch: String,
}

#[derive(Deserialize)]
struct Comparison {
    status: String,
}

#[derive(Deserialize)]
struct ChangedFile {
    filename: String,
}

struct Trailer {
    status: u16,
    remaining: Option<u32>,
    reset: Option<i64>,
    /// Set for the limit on many requests in a short time, which leaves `remaining` as it is.
    retry_after: Option<i64>,
}

impl<'a> Github<'a> {
    #[must_use = "only builds the client"]
    pub const fn new(exec: &'a Context, login: &'a Login) -> Self {
        Self { exec, login }
    }

    pub(crate) fn is_cancelled(self) -> bool {
        self.exec.is_cancelled()
    }

    pub(crate) fn login_problem(self) -> Option<String> {
        self.login.problem().map(str::to_owned)
    }

    pub fn pull(self, repo: &Repo, number: u32) -> Result<Pull, GithubError> {
        let answer: PullAnswer = read(&self.get(&format!("repos/{repo}/pulls/{number}"))?)?;
        let state = match (answer.merged, answer.state.as_str()) {
            (true, _) => PullState::Merged(
                answer
                    .merge_commit_sha
                    .as_deref()
                    .unwrap_or_default()
                    .parse()
                    .map_err(|error: BadSource| GithubError::BadAnswer(error.to_string()))?,
            ),
            (false, "open") => PullState::Open,
            (false, _) => PullState::Closed,
        };

        Ok(Pull {
            title: clean_title(&answer.title),
            state,
            base: branch(answer.base.reference)?,
            default_branch: branch(answer.base.repo.default_branch)?,
        })
    }

    /// Whether `revision` has `commit` in its history. The second page leaves out the file list.
    pub fn contains(
        self,
        repo: &Repo,
        revision: &Commit,
        commit: &Commit,
    ) -> Result<bool, GithubError> {
        if revision == commit {
            return Ok(true);
        }

        let path = format!("repos/{repo}/compare/{revision}...{commit}?per_page=1&page=2");
        let body = self.get(&path).map_err(|error| {
            if matches!(error, GithubError::NotFound) {
                GithubError::CommitsGone
            } else {
                error
            }
        })?;

        let answer: Comparison = read(&body)?;

        match answer.status.as_str() {
            "behind" | "identical" => Ok(true),
            "ahead" | "diverged" => Ok(false),
            other => Err(GithubError::BadAnswer(format!(
                "unknown comparison “{}”",
                clean_title(other)
            ))),
        }
    }

    /// The newest commit of each branch that exists.
    pub fn tips(
        self,
        repo: &Repo,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Commit>, GithubError> {
        let references = branches
            .iter()
            .filter(|name| is_branch(name))
            .map(|name| format!("{HEADS}{name}"));

        Ok(self
            .references(repo, references)?
            .into_iter()
            .filter_map(|(name, commit)| Some((name.strip_prefix(HEADS)?.to_owned(), commit)))
            .collect())
    }

    /// The newest commit of a pull request, which stays there after a merge.
    pub fn head(self, repo: &Repo, number: u32) -> Result<Commit, GithubError> {
        self.references(repo, core::iter::once(format!("refs/pull/{number}/head")))?
            .into_values()
            .next()
            .ok_or(GithubError::NotFound)
    }

    /// The first hundred files a pull request changes.
    pub fn changed_files(self, repo: &Repo, number: u32) -> Result<Vec<String>, GithubError> {
        let answer: Vec<ChangedFile> =
            read(&self.get(&format!("repos/{repo}/pulls/{number}/files?per_page=100"))?)?;

        Ok(answer.into_iter().map(|file| file.filename).collect())
    }

    /// One call that GitHub does not count.
    fn references(
        self,
        repo: &Repo,
        names: impl Iterator<Item = String>,
    ) -> Result<BTreeMap<String, Commit>, GithubError> {
        let mut args = vec![
            "ls-remote".to_owned(),
            "--".to_owned(),
            format!("https://github.com/{repo}"),
        ];

        args.extend(names);

        let listing = Invocation::new("git", args, TIMEOUT)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ASKPASS", "");

        let captured = self.exec.run(listing)?;

        if !captured.success() {
            return Err(unreachable(captured.stderr()));
        }

        Ok(captured
            .stdout()
            .lines()
            .filter_map(|line| {
                let (commit, name) = line.split_once('\t')?;
                Some((name.to_owned(), commit.parse().ok()?))
            })
            .collect())
    }

    fn get(self, path: &str) -> Result<String, GithubError> {
        let url = format!("https://api.github.com/{path}");
        let config = self.login.curl_config();
        let mut args = vec![
            // First, so a ~/.curlrc cannot add a proxy login or follow redirects.
            "-q",
            "-sS",
            "--max-time",
            CURL_SECONDS,
            "--proto",
            "=https",
            "-A",
            "DrakeFlake",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "X-GitHub-Api-Version: 2022-11-28",
            "-w",
            TRAILER,
        ];

        if config.is_some() {
            args.extend(["--config", "-"]);
        }

        args.extend(["--", &url]);

        let mut request = Invocation::new("curl", args, TIMEOUT)
            .failure(log::Level::Debug)
            .max_output(MAX_ANSWER);

        if let Some(config) = &config {
            request = request.input(config);
        }

        let captured = self.exec.run(request)?;

        if !captured.success() {
            return Err(unreachable(captured.stderr()));
        }

        let (body, trailer) = captured
            .stdout()
            .rsplit_once('\n')
            .and_then(|(body, line)| Some((body, Trailer::parse(line)?)))
            .ok_or_else(|| GithubError::BadAnswer("curl printed no status".to_owned()))?;

        trailer.check()?;
        Ok(body.to_owned())
    }
}

impl Trailer {
    fn parse(line: &str) -> Option<Self> {
        let mut fields = line.split(' ');

        Some(Self {
            status: fields.next()?.parse().ok()?,
            remaining: fields.next().and_then(|text| text.parse().ok()),
            reset: fields.next().and_then(|text| text.parse().ok()),
            retry_after: fields.next().and_then(|text| text.trim().parse().ok()),
        })
    }

    const fn check(&self) -> Result<(), GithubError> {
        match self.status {
            200 => Ok(()),
            401 => Err(GithubError::TokenRefused),
            429 => Err(GithubError::LimitReached(self.reset)),
            403 if matches!(self.remaining, Some(0)) => Err(GithubError::LimitReached(self.reset)),
            403 if self.retry_after.is_some() => Err(GithubError::LimitReached(None)),
            301 | 302 | 307 | 308 => Err(GithubError::Moved),
            404 => Err(GithubError::NotFound),
            code => Err(GithubError::Status(code)),
        }
    }
}

fn read<'a, T>(body: &'a str) -> Result<T, GithubError>
where
    T: Deserialize<'a>,
{
    serde_json::from_str(body).map_err(|error| GithubError::BadAnswer(error.to_string()))
}

fn branch(name: String) -> Result<String, GithubError> {
    if is_branch(&name) {
        Ok(name)
    } else {
        Err(GithubError::BadAnswer("unusable branch name".to_owned()))
    }
}

/// Strangers write titles, and one could hide text with control or direction characters.
fn clean_title(title: &str) -> String {
    title
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(MAX_TITLE)
        .collect()
}

fn unreachable(stderr: &str) -> GithubError {
    let line = stderr
        .lines()
        .rfind(|line| !line.trim().is_empty())
        .unwrap_or("no details");

    GithubError::Unreachable(line.trim().to_owned())
}

#[cfg(test)]
mod tests;
