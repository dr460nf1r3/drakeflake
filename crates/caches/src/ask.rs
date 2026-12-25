use core::str::FromStr;
use core::time::Duration;

use drakeflake_exec::{CURL_ARGS, Captured, Context, Invocation};
use serde::{Deserialize, Serialize};

use crate::entry::{CacheAddress, CacheKey};
use crate::error::CacheError;

const TIMEOUT: Duration = Duration::from_mins(2);
const MAX_BYTES: &str = "65536";
const MAX_NAME: usize = 50;
/// Written after the answer, which may lack a line break of its own.
const TRAILER: &str = "\n%{http_code} %{time_total}";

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
        Err(CacheError::Status(code)) if code == "401" || code == "404" => {
            return Err(CacheError::NotFound);
        }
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
    let mut args: Vec<String> = [
        "-I",
        "--parallel",
        "--parallel-max",
        "4",
        "-w",
        "%{urlnum} %{http_code}\n",
    ]
    .map(str::to_owned)
    .to_vec();

    for hash in hashes {
        args.extend([
            "-o".to_owned(),
            "/dev/null".to_owned(),
            "--url".to_owned(),
            format!("{}/{hash}.narinfo", address.as_str()),
        ]);
    }

    let captured = run(exec, args)?;

    let answers: Vec<(usize, &str)> = captured
        .stdout()
        .lines()
        .filter_map(|line| {
            let (number, code) = line.split_once(' ')?;
            Some((number.parse().ok()?, code))
        })
        .collect();

    let answer_to = |number: usize| {
        let (_, code) = answers.iter().find(|(answered, _)| *answered == number)?;
        has_path(code)
    };

    let found: Vec<Option<bool>> = (0..hashes.len()).map(answer_to).collect();

    if found.iter().any(Option::is_some) {
        return Ok(found);
    }

    // 000 stands for no answer at all.
    let refusal = answers.iter().find(|(_, code)| *code != "000");

    Err(refusal.map_or_else(
        || unreachable(&captured),
        |(_, code)| CacheError::Status((*code).to_owned()),
    ))
}

/// A server that is too busy or broken says nothing about the path.
fn has_path(code: &str) -> Option<bool> {
    match code {
        "200" => Some(true),
        // Nix reads a 403 like this too, because S3 sends it for a missing file of a bucket that cannot be listed.
        "403" | "404" | "410" => Some(false),
        _ => None,
    }
}

fn fetch(exec: &Context, url: &str) -> Result<(String, f64), CacheError> {
    let args = [
        "--max-time",
        "30",
        "--max-filesize",
        MAX_BYTES,
        "-w",
        TRAILER,
        "--",
        url,
    ];

    let captured = run(exec, args.map(str::to_owned).to_vec())?;

    if !captured.success() {
        return Err(unreachable(&captured));
    }

    let (text, trailer) = captured.stdout().rsplit_once('\n').unwrap_or_default();
    let (code, seconds) = trailer.split_once(' ').unwrap_or((trailer, ""));

    if code == "200" {
        Ok((text.to_owned(), seconds.parse().unwrap_or_default()))
    } else {
        Err(CacheError::Status(code.to_owned()))
    }
}

fn run(exec: &Context, args: Vec<String>) -> Result<Captured, CacheError> {
    let args = CURL_ARGS
        .into_iter()
        .chain(["--connect-timeout", "10"])
        .map(str::to_owned)
        .chain(args);

    exec.run(Invocation::new("curl", args, TIMEOUT).failure(log::Level::Debug))
        .map_err(CacheError::Run)
}

fn unreachable(captured: &Captured) -> CacheError {
    let line = captured.stderr().trim().lines().next_back();
    CacheError::Unreachable(line.unwrap_or("no details").to_owned())
}

#[cfg(test)]
mod tests;
