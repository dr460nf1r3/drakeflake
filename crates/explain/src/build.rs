use crate::Cause;
use crate::evaluation::quoted;
use crate::message::Message;

const DISK_NOTE: &str = "note: build failure may have been caused by lack of free disk space";

/// The daemon of Lix writes the sentence on one line, the others write it on two.
const LIX_BUILDER: &str = "builder for '";

pub fn is_consequence(message: &Message<'_>) -> bool {
    let head = message.head();

    let below = message
        .text()
        .iter()
        .filter_map(|line| line.strip_prefix("Reason: "))
        .any(|reason| {
            reason.ends_with(" dependency failed.") || reason.ends_with(" dependencies failed.")
        });

    let lix = head.contains(" of derivation '") && head.ends_with(" failed to build");

    below || lix
}

pub fn recognise(message: &Message<'_>) -> Option<Cause> {
    let text = message.text();

    if text
        .iter()
        .any(|line| line.contains("No space left on device") || line.contains(DISK_NOTE))
    {
        return Some(Cause::DiskFull);
    }

    hash_mismatch(message)
        .or_else(|| failed_builder(message))
        .or_else(|| text.iter().find_map(|line| failed_download(line)))
}

fn hash_mismatch(message: &Message<'_>) -> Option<Cause> {
    let derivation = quoted(
        message.head(),
        "hash mismatch in fixed-output derivation '",
        "'",
    )?;

    let after = |label: &str| {
        message
            .text()
            .iter()
            .find_map(|line| line.trim_start().strip_prefix(label))
            .map(|hash| hash.trim().to_owned())
    };

    Some(Cause::HashMismatch {
        derivation: derivation.to_owned(),
        specified: after("specified:")?,
        got: after("got:")?,
    })
}

fn failed_builder(message: &Message<'_>) -> Option<Cause> {
    let head = message.head();

    let derivation = if let Some(derivation) = quoted(head, "Cannot build '", "'.") {
        message
            .text()
            .iter()
            .any(|line| line.starts_with("Reason: builder failed "))
            .then_some(derivation)?
    } else {
        let derivation = quoted(head, LIX_BUILDER, "' failed ")?;
        head.contains(" with exit code ").then_some(derivation)?
    };

    let log: Vec<&str> = message
        .text()
        .iter()
        .filter_map(|line| line.trim_start().strip_prefix('>'))
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect();

    let cause = collision(&log)
        .or_else(|| failed_fetch(&log))
        .unwrap_or_else(|| Cause::BuilderFailed {
            derivation: derivation.to_owned(),
            log: log.iter().map(|line| (*line).to_owned()).collect(),
        });

    Some(cause)
}

fn collision(log: &[&str]) -> Option<Cause> {
    let older = log.iter().find_map(|line| {
        let (first, second) = line
            .strip_prefix("pkgs.buildEnv error: ")
            .unwrap_or(line)
            .strip_prefix("collision between ")?
            .split_once(" and ")?;

        Some(vec![unquoted(first), unquoted(second)])
    });

    let newer = || {
        let mut lines = log
            .iter()
            .skip_while(|line| !line.contains("two given paths contain a conflicting subpath:"))
            .skip(1);

        let first = lines.next()?.strip_suffix(" and")?;
        Some(vec![unquoted(first), unquoted(lines.next()?)])
    };

    Some(Cause::Collision {
        paths: older.or_else(newer)?,
    })
}

fn unquoted(path: &str) -> String {
    path.trim().trim_matches(['`', '\'']).to_owned()
}

/// What `fetchurl` of nixpkgs says once it gave up on every address.
fn failed_fetch(log: &[&str]) -> Option<Cause> {
    log.iter().find(|line| {
        line.starts_with("error: cannot download ") && line.ends_with(" from any mirror")
    })?;

    let url = log
        .iter()
        .rev()
        .find_map(|line| line.strip_prefix("trying "))?;

    let status = log.iter().rev().find_map(|line| {
        let (_, code) = line.split_once("The requested URL returned error: ")?;
        code.split_whitespace().next()?.parse().ok()
    });

    Some(Cause::Network {
        host: host_of(url)?,
        status,
    })
}

fn failed_download(line: &str) -> Option<Cause> {
    let (_, rest) = line.split_once("unable to download '")?;
    let (url, problem) = rest.split_once("': ")?;

    let status = problem
        .strip_prefix("HTTP error ")
        .and_then(|code| code.split_whitespace().next())
        .and_then(|code| code.parse().ok());

    Some(Cause::Network {
        host: host_of(url)?,
        status,
    })
}

fn host_of(url: &str) -> Option<String> {
    let (_, rest) = url.split_once("://")?;
    let place = rest.split(['/', '?', '#']).next()?;
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);

    (!host.is_empty()).then(|| host.to_owned())
}
