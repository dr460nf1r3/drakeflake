use core::fmt;
use core::str::FromStr;

use serde::Serialize;

const PAGES: [(&str, &str); 2] = [
    ("https://github.com/", "github"),
    ("https://gitlab.com/", "gitlab"),
];

const SCHEMES: [&str; 5] = [
    "github:",
    "gitlab:",
    "sourcehut:",
    "git+https://",
    "tarball+https://",
];

/// What Nix takes as a tarball without `tarball+`.
const ARCHIVES: [&str; 7] = [
    ".zip", ".tar", ".tgz", ".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst",
];

/// A flake on the network. Never read as an option, a local path or an output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FlakeReference(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadReference;

impl FlakeReference {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name of the repository, or of the file.
    #[must_use = "only builds the name"]
    pub fn suggested_name(&self) -> String {
        let (scheme, rest) = self.0.split_once(':').unwrap_or_default();
        let path = rest.split('?').next().unwrap_or(rest).trim_matches('/');

        let last = if ["github", "gitlab", "sourcehut"].contains(&scheme) {
            path.split('/').nth(1)
        } else {
            path.split('/').next_back()
        };

        let name = last.unwrap_or_default();
        let name = name.split_once(".tar").map_or(name, |(name, _)| name);
        let name = name.trim_end_matches(".git").trim_end_matches(".zip");

        // The name can end up in the pattern of `outputs`, where Nix wants an identifier.
        name.rsplit("%2F")
            .next()
            .unwrap_or(name)
            .to_lowercase()
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_owned()
    }
}

impl FromStr for FlakeReference {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();

        let page = PAGES.iter().find_map(|(address, forge)| {
            let path = text.strip_prefix(address)?;
            (!is_archive(path)).then(|| from_page(forge, path))
        });

        let reference = page
            .unwrap_or_else(|| Some(text.to_owned()))
            .ok_or(BadReference)?;

        let known = SCHEMES.iter().any(|scheme| {
            reference
                .strip_prefix(scheme)
                .is_some_and(|rest| rest.contains('/') && !rest.starts_with('/'))
        }) || (reference.starts_with("https://") && is_archive(&reference));

        let plain = reference.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b':' | b'/'
                        | b'.'
                        | b'-'
                        | b'_'
                        | b'~'
                        | b'+'
                        | b'%'
                        | b'?'
                        | b'='
                        | b'&'
                        | b'@'
                )
        });

        if known && plain {
            Ok(Self(reference))
        } else {
            Err(BadReference)
        }
    }
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "This is not the address of a flake. Use github:owner/repository, the address of a repository on GitHub or GitLab, git+https:// or the https:// address of a tarball.",
        )
    }
}

impl core::error::Error for BadReference {}

fn is_archive(address: &str) -> bool {
    let path = address.split('?').next().unwrap_or(address);
    ARCHIVES.iter().any(|ending| path.ends_with(ending))
}

/// Turns the page of a repository or of one of its branches into a reference.
fn from_page(forge: &str, path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next()?.trim_end_matches('/');

    let (repository, branch) = if forge == "gitlab" {
        path.split_once("/-/")
            .map_or((path, None), |(repository, rest)| {
                (repository, rest.strip_prefix("tree/"))
            })
    } else {
        let end = path
            .match_indices('/')
            .nth(1)
            .map_or(path.len(), |(at, _)| at);

        let (repository, rest) = path.split_at_checked(end)?;
        (repository, rest.strip_prefix("/tree/"))
    };

    let (owner, name) = repository.rsplit_once('/')?;
    let name = name.trim_end_matches(".git");

    if owner.is_empty() || name.is_empty() {
        return None;
    }

    // A GitLab group can hold more groups.
    let owner = owner.replace('/', "%2F");

    Some(branch.map_or_else(
        || format!("{forge}:{owner}/{name}"),
        |branch| format!("{forge}:{owner}/{name}/{branch}"),
    ))
}

#[cfg(test)]
mod tests;
