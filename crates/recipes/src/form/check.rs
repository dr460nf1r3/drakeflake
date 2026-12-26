use std::path::Path;

use serde::Serialize;

use crate::recipe::{Check, Question, QuestionKind};
use crate::world::World;

/// How the answer names a secret of sops-nix.
pub const SOPS: &str = "sops:";

const KEY_TYPES: [&str; 7] = [
    "ssh-ed25519",
    "ssh-rsa",
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

/// Why a typed answer cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    Empty,
    SeveralLines,
    NotANumber,
    OutOfRange,
    NotAPath,
    NotAPublicKey,
    /// It must never reach a file.
    PrivateKey,
    NotADomain,
    NotAnEmail,
    NotAWord,
    NotATime,
    /// Everybody can read the flake and the store.
    ReadableByAll,
    NoSuchSecret,
}

/// The answer without the spaces around it, one line for each item of a list.
pub fn tidy(kind: QuestionKind, answer: &str) -> String {
    if kind == QuestionKind::List {
        let lines: Vec<&str> = answer
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();

        lines.join("\n")
    } else {
        answer.trim().to_owned()
    }
}

/// `answer` is tidy.
pub fn problem(question: &Question, answer: &str, world: &World<'_>) -> Option<Problem> {
    if answer.is_empty() {
        return (!question.optional).then_some(Problem::Empty);
    }

    // A private key has several lines too, and this is the reason to tell.
    if answer.contains("PRIVATE KEY") {
        return Some(Problem::PrivateKey);
    }

    if question.kind != QuestionKind::List && answer.chars().any(char::is_control) {
        return Some(Problem::SeveralLines);
    }

    match question.kind {
        QuestionKind::Number => number(question, answer),
        QuestionKind::Secret => secret(answer, world),
        QuestionKind::Choice
        | QuestionKind::Switch
        | QuestionKind::Who
        | QuestionKind::Text
        | QuestionKind::List => {
            let check = question.check?;
            answer.lines().find_map(|line| wrong(check, line))
        }
    }
}

fn number(question: &Question, answer: &str) -> Option<Problem> {
    let Ok(number) = answer.parse::<i64>() else {
        return Some(Problem::NotANumber);
    };

    let fits = question.min.is_none_or(|min| number >= min)
        && question.max.is_none_or(|max| number <= max);

    (!fits).then_some(Problem::OutOfRange)
}

fn secret(answer: &str, world: &World<'_>) -> Option<Problem> {
    if let Some(name) = answer.strip_prefix(SOPS) {
        return (!world.secrets.iter().any(|secret| secret == name))
            .then_some(Problem::NoSuchSecret);
    }

    let path = Path::new(answer);

    let is_public =
        path.starts_with("/nix/store") || world.flake.is_some_and(|flake| path.starts_with(flake));

    match wrong(Check::Path, answer) {
        None if is_public => Some(Problem::ReadableByAll),
        found => found,
    }
}

fn wrong(check: Check, text: &str) -> Option<Problem> {
    let (is_right, problem) = match check {
        Check::Path => (is_path(text), Problem::NotAPath),
        Check::SshKey => (is_public_key(text), Problem::NotAPublicKey),
        Check::Domain => (is_domain(text), Problem::NotADomain),
        Check::Email => (
            text.split_once('@')
                .is_some_and(|(name, domain)| is_plain(name) && is_domain(domain)),
            Problem::NotAnEmail,
        ),
        Check::Word => (
            text.chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')),
            Problem::NotAWord,
        ),
        Check::Time => (is_time(text), Problem::NotATime),
    };

    (!is_right).then_some(problem)
}

fn is_path(text: &str) -> bool {
    text.starts_with('/') && !text.split('/').any(|part| part == "..")
}

/// The data of each type starts with the length of its name, which is `AAAA` in Base64.
fn is_public_key(text: &str) -> bool {
    let mut parts = text.split_whitespace();

    let is_known = parts.next().is_some_and(|name| KEY_TYPES.contains(&name));

    is_known
        && parts.next().is_some_and(|data| {
            data.len() > 60
                && data.starts_with("AAAA")
                && data
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '='))
        })
}

fn is_plain(text: &str) -> bool {
    !text.is_empty() && !text.contains(|ch: char| ch.is_whitespace() || ch == '@')
}

fn is_domain(text: &str) -> bool {
    text.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    })
}

fn is_time(text: &str) -> bool {
    let below = |part: &str, end: u8| {
        part.len() == 2
            && part.chars().all(|ch| ch.is_ascii_digit())
            && part.parse::<u8>().is_ok_and(|number| number < end)
    };

    text.split_once(':')
        .is_some_and(|(hour, minute)| below(hour, 24) && below(minute, 60))
}

#[cfg(test)]
mod tests;
