use core::time::Duration;
use std::env::var_os;
use std::ffi::OsString;

use drakeflake_exec::{Captured, Context, ExecError, Invocation, redact_urls};

use crate::error::LockError;

const REMOTE_TIMEOUT: Duration = Duration::from_secs(30);
const SSH_VAR: &str = "GIT_SSH_COMMAND";
const UNREADABLE_REMOTE: &str = "fatal: Could not read from remote repository.";

pub fn remote_rev(
    exec: &Context,
    remote: &str,
    reference: Option<&str>,
) -> Result<String, LockError> {
    let pattern = reference.unwrap_or("HEAD");

    // No password prompts: a private repository just fails the check.
    let mut listing = Invocation::new("git", ["ls-remote", "--", remote, pattern], REMOTE_TIMEOUT)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("LC_ALL", "C");

    if !remote.starts_with("http") {
        listing = listing.env(SSH_VAR, ssh_command(exec, var_os(SSH_VAR))?);
    }

    let captured = exec.run(listing)?;

    ls_remote_rev(&captured, reference)
}

/// The variable replaces `core.sshCommand`, which can name the key of a private repository.
fn ssh_command(exec: &Context, chosen: Option<OsString>) -> Result<OsString, LockError> {
    let mut command = if let Some(chosen) = chosen {
        chosen
    } else {
        let asked = Invocation::new(
            "git",
            ["config", "--get", "core.sshCommand"],
            REMOTE_TIMEOUT,
        );

        let captured = exec.run(asked)?;
        let configured = captured.stdout().trim();

        if captured.success() && !configured.is_empty() {
            configured.into()
        } else {
            "ssh".into()
        }
    };

    command.push(" -oBatchMode=yes");
    Ok(command)
}

fn ls_remote_rev(captured: &Captured, reference: Option<&str>) -> Result<String, LockError> {
    let pattern = reference.unwrap_or("HEAD");

    if !captured.success() {
        return Err(LockError::Git(
            git_failure(captured.stderr())
                .unwrap_or("git ls-remote failed")
                .to_owned(),
        ));
    }

    pick_rev(captured.stdout(), reference)
        .ok_or_else(|| LockError::NotFoundUpstream(pattern.to_owned()))
}

/// Over ssh, git ends with general advice, and the cause is what the server or ssh printed before.
fn git_failure(stderr: &str) -> Option<&str> {
    match stderr.split_once(UNREADABLE_REMOTE) {
        Some((before, _)) => last_line(before).or(Some(UNREADABLE_REMOTE)),
        None => last_line(stderr),
    }
}

fn last_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).rfind(|line| !line.is_empty())
}

pub fn pick_rev(output: &str, reference: Option<&str>) -> Option<String> {
    let refs: Vec<(&str, &str)> = output
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect();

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
        .find_map(|name| refs.iter().find(|(_, listed)| listed == name))
        .map(|(rev, _)| *rev)
        .filter(|rev| is_full_rev(rev))
        .map(str::to_owned)
}

/// Git names a commit by 40 (SHA-1) or 64 (SHA-256) hex digits, and anything else must not reach a flake reference.
pub fn is_full_rev(rev: &str) -> bool {
    matches!(rev.len(), 40 | 64) && rev.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn immutable_link(exec: &Context, url: &str) -> Result<Option<String>, LockError> {
    let max_time = REMOTE_TIMEOUT.as_secs().to_string();
    let args = [
        "-q",
        "-sSIL",
        "--fail",
        "--max-time",
        &max_time,
        "--proto",
        "=https,http",
        "--proto-redir",
        "=https,http",
        "--",
        url,
    ];

    let captured = exec
        .run(Invocation::new("curl", args, REMOTE_TIMEOUT))
        .map_err(|error| match error {
            ExecError::Spawn {
                program: _,
                cause: _,
            } => LockError::CurlUnavailable(error),
            ExecError::Cancelled(_)
            | ExecError::TimedOut {
                program: _,
                after: _,
            }
            | ExecError::Wait {
                program: _,
                cause: _,
            }
            | ExecError::NotADirectory { program: _, dir: _ }
            | ExecError::Failed(_)
            | ExecError::OutputTooLarge {
                program: _,
                limit: _,
            } => LockError::Exec(error),
        })?;

    if !captured.success() {
        return Err(LockError::Curl(captured.stderr().trim().to_owned()));
    }

    let link = parse_immutable_link(captured.stdout());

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
