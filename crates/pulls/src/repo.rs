use core::fmt;
use core::str::FromStr;

pub use drakeflake_state::Repo;

/// What the user typed to name a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullReference {
    /// Only a number, which means nixpkgs.
    Number(u32),
    Address(Repo, u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadReference {
    Pull,
}

impl FromStr for PullReference {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();

        if let Ok(number) = pull_number(text.strip_prefix('#').unwrap_or(text)) {
            return Ok(Self::Number(number));
        }

        let address = text
            .strip_prefix("https://")
            .or_else(|| text.strip_prefix("http://"))
            .unwrap_or(text);

        let address = address.strip_prefix("www.").unwrap_or(address);

        let (repo, number) = match address.strip_prefix("github.com/") {
            Some(path) => {
                let (repo, rest) = path.split_once("/pull/").ok_or(BadReference::Pull)?;
                let number = rest
                    .split(['/', '?', '#'])
                    .next()
                    .ok_or(BadReference::Pull)?;

                (repo, number)
            }
            None => address.split_once('#').ok_or(BadReference::Pull)?,
        };

        let repo = repo.parse().or(Err(BadReference::Pull))?;

        Ok(Self::Address(repo, pull_number(number)?))
    }
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pull => {
                "Enter a number such as 605218, or an address such as https://github.com/NixOS/nixpkgs/pull/605218."
            }
        })
    }
}

impl core::error::Error for BadReference {}

/// `parse` alone would accept a leading `+`.
fn pull_number(text: &str) -> Result<u32, BadReference> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());

    text.parse()
        .ok()
        .filter(|number| digits && *number > 0)
        .ok_or(BadReference::Pull)
}

/// Whether the name can go into an address and a `git` argument.
pub fn is_branch(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(['-', '/'])
        && !name.contains("..")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/'))
}

#[cfg(test)]
mod tests;
