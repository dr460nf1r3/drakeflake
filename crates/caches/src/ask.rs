use core::str::FromStr;
use core::time::Duration;

use drakeflake_exec::Context;
use drakeflake_request::{Detail, Request, statuses};
use serde::{Deserialize, Serialize};

use crate::entry::{CacheAddress, CacheKey};
use crate::error::CacheError;

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_BYTES: usize = 64 * 1024;
const MAX_NAME: usize = 50;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CacheInfo {
    pub store_dir: String,
    /// Nix asks the cache with the lowest number first.
    pub priority: Option<u32>,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachixName(String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cachix {
    pub address: CacheAddress,
    pub keys: Vec<CacheKey>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    uri: String,
    public_signing_keys: Vec<String>,
}

impl FromStr for CachixName {
    type Err = CacheError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let valid = (1..=MAX_NAME).contains(&text.len())
            && text
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'));

        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(CacheError::Name)
        }
    }
}

pub fn cachix(exec: &Context, name: &CachixName) -> Result<Cachix, CacheError> {
    let (text, _) = match fetch(exec, &format!("https://cachix.org/api/v1/cache/{}", name.0)) {
        // Cachix answers so for a private cache and for none.
        Err(CacheError::Status(401 | 404)) => return Err(CacheError::NotFound),
        other => other?,
    };

    let answer: Answer = serde_json::from_str(&text).map_err(CacheError::BadAnswer)?;

    let keys = answer
        .public_signing_keys
        .iter()
        .map(|key| key.parse())
        .collect::<Result<Vec<_>, _>>()?;

    if keys.is_empty() {
        return Err(CacheError::NotFound);
    }

    Ok(Cachix {
        address: answer.uri.parse()?,
        keys,
    })
}

pub fn info(exec: &Context, address: &CacheAddress) -> Result<CacheInfo, CacheError> {
    let (text, seconds) = fetch(exec, &format!("{}/nix-cache-info", address.as_str()))?;

    let value = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .map(str::trim)
    };

    Ok(CacheInfo {
        store_dir: value("StoreDir").ok_or(CacheError::NoCache)?.to_owned(),
        priority: value("Priority").and_then(|priority| priority.parse().ok()),
        seconds,
    })
}

/// Whether the cache has each of the store paths, `None` without an answer. It learns their `hashes`, and nothing else.
pub fn holds(
    exec: &Context,
    address: &CacheAddress,
    hashes: &[&str],
) -> Result<Vec<Option<bool>>, CacheError> {
    let urls: Vec<String> = hashes
        .iter()
        .map(|hash| format!("{}/{hash}.narinfo", address.as_str()))
        .collect();

    let answers = statuses(exec, &urls)?;
    let found: Vec<Option<bool>> = answers.iter().map(|status| has_path((*status)?)).collect();

    match answers.iter().flatten().next() {
        Some(refusal) if found.iter().all(Option::is_none) => Err(CacheError::Status(*refusal)),
        _ => Ok(found),
    }
}

/// A server that is too busy or broken says nothing about the path.
const fn has_path(status: u16) -> Option<bool> {
    match status {
        200 => Some(true),
        // Nix reads a 403 like this too, because S3 sends it for a missing file of a bucket that cannot be listed.
        403 | 404 | 410 => Some(false),
        _ => None,
    }
}

fn fetch(exec: &Context, url: &str) -> Result<(String, f64), CacheError> {
    let answer = Request::new(url, TIMEOUT, MAX_BYTES)
        .details(&[Detail::Seconds])
        .get(exec)?;

    match answer.status {
        200 => {
            let seconds = answer.details.concat().parse().unwrap_or_default();
            Ok((answer.body, seconds))
        }
        code => Err(CacheError::Status(code)),
    }
}

#[cfg(test)]
mod tests;
