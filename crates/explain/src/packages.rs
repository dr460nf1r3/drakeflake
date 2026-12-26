use crate::evaluation::split_quoted;
use crate::message::Message;
use crate::{Cause, Refusal};

pub fn recognise(message: &Message<'_>) -> Option<Cause> {
    let head = message.head();
    let (package, rest) = split_quoted(head, "Refusing to evaluate package '", "' in ")?;
    let (_, reason) = rest.split_once(" because it ")?;
    let package = package.to_owned();

    if let Some(licence) = reason.strip_prefix("has an unfree license (") {
        let licence = licence.trim_end_matches(')').trim_matches(['‘', '’']);

        return Some(Cause::Refused {
            package,
            refusal: Refusal::Unfree(licence.to_owned()),
        });
    }

    if reason.starts_with("is marked as insecure") {
        return Some(Cause::Refused {
            package,
            refusal: Refusal::Insecure(known_issues(message.text())),
        });
    }

    let broken = reason.starts_with("is marked as broken")
        || (reason.starts_with("has problems:")
            && message
                .text()
                .iter()
                .any(|line| line.starts_with("- broken: ")));

    broken.then_some(Cause::Broken { package })
}

fn known_issues(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .skip_while(|line| **line != "Known issues:")
        .skip(1)
        .map_while(|line| line.trim_start().strip_prefix("- "))
        .map(str::to_owned)
        .collect()
}
