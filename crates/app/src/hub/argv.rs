use std::ffi::{OsStr, OsString};

use super::terminal::quote;

pub(super) fn arg(value: impl Into<OsString>) -> OsString {
    value.into()
}

pub(super) fn echo(program: &OsStr, args: &[OsString]) -> String {
    args.iter().fold(
        format!("$ {}", quote_if_needed(&program.to_string_lossy())),
        |mut line, arg| {
            line.push(' ');
            line.push_str(&quote_if_needed(&arg.to_string_lossy()));
            line
        },
    )
}

/// `word` as a shell takes it, without quotes where it needs none.
fn quote_if_needed(word: &str) -> String {
    let is_plain = !word.is_empty()
        && !word.starts_with('#')
        && word
            .chars()
            .all(|ch| ch.is_alphanumeric() || ",._/:@=+-#^%".contains(ch));

    if is_plain {
        word.to_owned()
    } else {
        quote(word)
    }
}

#[cfg(test)]
mod tests;
