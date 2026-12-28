//! Packages that the configuration lists twice.

use core::ops::Range;
use std::collections::BTreeSet;

use drakeflake_edit::{ListedPackage, listed_packages};
use drakeflake_validate::site_at;

use crate::finding::{Finding, Fix, Kind, Replacement};
use crate::inputs::SourceFile;

type Entry<'a> = (&'a SourceFile, ListedPackage);

/// `used` are the files that set `option`, the packages of the loaded target.
pub fn package_findings(
    files: &[SourceFile],
    option: &str,
    used: &[String],
    generated: impl Fn(&SourceFile) -> bool,
) -> Vec<Finding> {
    // Generated files first, so the finding names the entry written by hand.
    let mut sorted: Vec<&SourceFile> = files.iter().collect();
    sorted.sort_by_key(|file| !generated(file));

    let used = used_names(files, used);
    let mut seen: Vec<Entry<'_>> = Vec::new();
    let mut findings = Vec::new();

    for file in sorted {
        for listed in listed_packages(&file.text) {
            let entry = (file, listed);

            // Only a repeat in the same file has a fix, so it goes before one in another file.
            let first = seen
                .iter()
                .filter(|other| repeats(other, &entry, (option, &used)))
                .min_by_key(|(other, _)| other.name != file.name);

            if let Some(first) = first
                && !generated(file)
            {
                findings.push(finding(first, &entry));
            }

            seen.push(entry);
        }
    }

    findings
}

/// The path of `hosts/beta/a.nix` also ends with the name `a.nix`, so the longest name counts.
fn used_names<'a>(files: &'a [SourceFile], used: &[String]) -> BTreeSet<&'a str> {
    used.iter()
        .filter_map(|path| {
            files
                .iter()
                .map(|file| file.name.as_str())
                .filter(|name| {
                    path.strip_suffix(name)
                        .is_some_and(|folder| folder.ends_with('/'))
                })
                .max_by_key(|name| name.len())
        })
        .collect()
}

fn repeats(
    (first_file, first): &Entry<'_>,
    (file, next): &Entry<'_>,
    (option, used): (&str, &BTreeSet<&str>),
) -> bool {
    if first_file.name == file.name {
        return next.repeats(first);
    }

    next.option().as_str() == option
        && next.repeats_across_files(first)
        && [first_file, file]
            .iter()
            .all(|file| used.contains(file.name.as_str()))
}

fn finding((first_file, first): &Entry<'_>, (file, next): &Entry<'_>) -> Finding {
    let place = site_at(&first_file.text, first.range().start);

    Finding {
        kind: Kind::RepeatedPackage {
            file: first_file.name.clone(),
            line: place.line,
        },
        file: file.name.clone(),
        site: site_at(&file.text, next.range().start),
        text: next.package().to_string(),
        // Another host may import only one of two files.
        fix: (first_file.name == file.name)
            .then(|| removal(&file.text, gone(&file.text, &next.range())?))
            .flatten()
            .map(Fix::Replace),
    }
}

fn removal(text: &str, range: Range<usize>) -> Option<Replacement> {
    Some(Replacement {
        old: text.get(range.clone())?.to_owned(),
        range,
        new: String::new(),
    })
}

/// The whole line when the entry is alone on it. A line break before the entry stays otherwise,
/// since it can end a comment.
fn gone(text: &str, own: &Range<usize>) -> Option<Range<usize>> {
    let before = text.get(..own.start)?;
    let after = text.get(own.end..)?;
    let start = before.trim_end().len();
    let spaces = after.len() - after.trim_start().len();

    let line_start = before.get(start..)?.rfind('\n').map(|at| start + at + 1);
    let line_end = after.get(..spaces)?.find('\n').map(|at| own.end + at + 1);

    Some(match (line_start, line_end) {
        (Some(from), Some(to)) => from..to,
        (Some(_), None) => own.start..own.end + spaces,
        (None, _) => start..own.end,
    })
}

#[cfg(test)]
mod tests;
