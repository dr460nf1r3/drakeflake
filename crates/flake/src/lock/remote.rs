use core::time::Duration;

use drakeflake_exec::{Context, redact_urls};
use drakeflake_request::{Request, references};

use crate::error::LockError;

const TARBALL_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_HEADERS: usize = 1024 * 1024;

pub fn remote_rev(
    exec: &Context,
    remote: &str,
    reference: Option<&str>,
) -> Result<String, LockError> {
    let pattern = reference.unwrap_or("HEAD");
    let listed = references(exec, remote, [pattern])?;

    let wanted = reference.map_or_else(
        || vec!["HEAD".to_owned()],
        |name| {
            vec![
                format!("refs/heads/{name}"),
                format!("refs/tags/{name}^{{}}"),
                format!("refs/tags/{name}"),
                name.to_owned(),
            ]
        },
    );

    wanted
        .iter()
        .find_map(|name| listed.iter().find(|listed| listed.name == *name))
        .filter(|found| is_full_rev(&found.commit))
        .map(|found| found.commit.clone())
        .ok_or_else(|| LockError::NotFoundUpstream(pattern.to_owned()))
}

/// Git names a commit by 40 (SHA-1) or 64 (SHA-256) hex digits, and anything else must not reach a flake reference.
pub fn is_full_rev(rev: &str) -> bool {
    matches!(rev.len(), 40 | 64) && rev.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn immutable_link(exec: &Context, url: &str) -> Result<Option<String>, LockError> {
    // Nix itself accepts a tarball over http.
    let answer = Request::new(url, TARBALL_TIMEOUT, MAX_HEADERS)
        .allow_http()
        .follow()
        .head(exec)?;

    let link = parse_immutable_link(&answer.body);

    log::debug!(
        "immutable link of {}: {}",
        redact_urls(url),
        redact_urls(&format!("{link:?}"))
    );
    Ok(link)
}

pub fn parse_immutable_link(headers: &str) -> Option<String> {
    headers
        .lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.trim().eq_ignore_ascii_case("link").then_some(value)
        })
        .flat_map(split_link_entries)
        .filter(|entry| {
            let lower = entry.to_ascii_lowercase();
            lower.contains("rel=\"immutable\"") || lower.contains("rel='immutable'")
        })
        .filter_map(|entry| {
            let start = entry.find('<')?;
            let rest = entry.get(start..)?;
            let end = rest.find('>')?;
            entry.get(start + 1..start + end).map(str::to_owned)
        })
        .last()
}

/// Only reads forward, since the split keeps the bracket and quote state of what came before.
fn split_link_entries(value: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_usize;
    let mut quote = None;

    value
        .split(move |ch| {
            match ch {
                '<' if quote.is_none() => depth += 1,
                '>' if quote.is_none() => depth = depth.saturating_sub(1),
                '"' | '\'' if depth == 0 => {
                    if quote == Some(ch) {
                        quote = None;
                    } else {
                        quote = quote.or(Some(ch));
                    }
                }
                ',' => return depth == 0 && quote.is_none(),
                _ => {}
            }

            false
        })
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
}

pub fn without_query(url: &str) -> &str {
    url.split_once('?').map_or(url, |(path, _)| path)
}

pub fn percent_decode(text: &str) -> String {
    let mut out = Vec::with_capacity(text.len());
    let mut chars = text.chars();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            let exact = hex.len() == 2 && hex.bytes().all(|byte| byte.is_ascii_hexdigit());

            if let Some(byte) = exact.then(|| u8::from_str_radix(&hex, 16).ok()).flatten() {
                out.push(byte);
            } else {
                out.push(b'%');
                out.extend_from_slice(hex.as_bytes());
            }
        } else {
            let mut buffer = [0_u8; 4];
            out.extend_from_slice(ch.encode_utf8(&mut buffer).as_bytes());
        }
    }

    String::from_utf8_lossy(&out).into_owned()
}

pub fn query_param(url: &str, key: &str) -> Option<String> {
    url.split_once('?')?
        .1
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| percent_decode(value))
}

pub fn release_name(url: &str) -> String {
    let path = without_query(url);
    path.rsplit('/').nth(1).unwrap_or(path).to_owned()
}

#[cfg(test)]
mod tests;
