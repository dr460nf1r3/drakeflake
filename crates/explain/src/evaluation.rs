use drakeflake_render::OptionName;

use crate::Cause;
use crate::message::Message;
use crate::options::files_in;

pub fn recognise(message: &Message<'_>) -> Option<Cause> {
    of_options(message).or_else(|| of_language(message))
}

fn of_language(message: &Message<'_>) -> Option<Cause> {
    let head = message.head();
    let at = message.place();

    if let Some(name) = quoted(head, "undefined variable '", "'") {
        return Some(Cause::UndefinedVariable {
            name: name.to_owned(),
            at,
        });
    }

    if let Some(name) = quoted(head, "attribute '", "' missing") {
        return Some(Cause::MissingAttribute {
            in_packages: message.source().contains(&format!("pkgs.{name}")),
            name: name.to_owned(),
            at,
        });
    }

    if let Some(problem) = head.strip_prefix("syntax error, ") {
        return Some(Cause::Syntax {
            message: problem.to_owned(),
            at,
        });
    }

    if head == "infinite recursion encountered" {
        return Some(Cause::Recursion { at });
    }

    let (file, rest) = split_quoted(head, "Path '", "' in the repository \"")?;
    let folder = rest.strip_suffix("\" is not tracked by Git.")?;

    Some(Cause::Untracked {
        file: format!("{folder}/{file}"),
    })
}

fn of_options(message: &Message<'_>) -> Option<Cause> {
    let head = message.head();
    let files = || files_in(message.text().iter().copied());

    if let Some(failed) = message.text().strip_prefix(&["Failed assertions:"]) {
        return Some(Cause::Assertion {
            failed: assertions(failed),
        });
    }

    if let Some((name, rest)) =
        split_quoted(head, "A definition for option `", "' is not of type `")
    {
        return Some(Cause::WrongType {
            name: name.into(),
            expected: rest
                .split_once("'.")
                .map_or(rest, |(kind, _)| kind)
                .to_owned(),
            files: files(),
        });
    }

    let (name, rest) = split_quoted(head, "The option `", "' ")?;
    let name = OptionName::from(name);

    if rest.starts_with("does not exist.") {
        Some(Cause::UnknownOption {
            name,
            files: files(),
        })
    } else if rest.starts_with("has conflicting definition values:") {
        Some(Cause::Conflict {
            name,
            files: files(),
        })
    } else if rest.starts_with("was accessed but has no value defined.") {
        Some(Cause::NoValue { name })
    } else {
        None
    }
}

fn assertions(lines: &[&str]) -> Vec<String> {
    lines
        .join("\n")
        .split("\n- ")
        .map(|text| text.strip_prefix("- ").unwrap_or(text).trim())
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn quoted<'a>(text: &'a str, before: &str, after: &str) -> Option<&'a str> {
    split_quoted(text, before, after).map(|(name, _)| name)
}

pub fn split_quoted<'a>(text: &'a str, before: &str, after: &str) -> Option<(&'a str, &'a str)> {
    text.strip_prefix(before)?.split_once(after)
}
