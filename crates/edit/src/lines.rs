use core::cmp::Reverse;
use core::ops::Range;

use crate::error::EditError;

pub type Edit = (Range<usize>, String);

/// The `edits` must not overlap.
pub fn apply(text: &str, mut edits: Vec<Edit>) -> Result<String, EditError> {
    edits.sort_by_key(|(range, _)| Reverse(range.start));
    let mut done = text.to_owned();

    for (range, new) in edits {
        done.replace_range(range, &new);
    }

    if rnix::Root::parse(&done).errors().is_empty() {
        Ok(done)
    } else {
        Err(EditError::Broken)
    }
}

/// On a line of its own when the neighbour at `start..end` has one.
#[must_use = "the text is not changed in place"]
pub fn insert_after(text: &str, end: usize, start: usize, statement: &str) -> String {
    let (at, addition) = addition(text, &(start..end), statement);
    let (before, after) = text.split_at_checked(at).unwrap_or((text, ""));
    format!("{before}{addition}{after}")
}

pub fn addition(text: &str, neighbour: &Range<usize>, statement: &str) -> (usize, String) {
    indentation(text, neighbour.start).map_or_else(
        || (neighbour.end, format!(" {statement}")),
        |indentation| {
            (
                neighbour.end + comment_length(text, neighbour.end),
                format!("\n{indentation}{statement}"),
            )
        },
    )
}

/// With its comment and line break when nothing else is on the line.
#[must_use = "only computes the range"]
pub fn whole_line(text: &str, range: Range<usize>) -> Range<usize> {
    let Some(indentation) = indentation(text, range.start) else {
        return range;
    };

    let end = range.end + comment_length(text, range.end);
    let rest = text.get(end..).unwrap_or_default();

    if rest.starts_with('\n') {
        range.start - indentation.len()..end + 1
    } else {
        range
    }
}

/// `None` when something else stands before `at` on its line.
#[must_use = "only reads the text"]
pub fn indentation(text: &str, at: usize) -> Option<&str> {
    let line = text.get(..at)?.rsplit('\n').next()?;
    line.trim().is_empty().then_some(line)
}

pub fn line_indentation(text: &str, at: usize) -> &str {
    let line = text
        .get(..at)
        .and_then(|before| before.rsplit('\n').next())
        .unwrap_or_default();

    line.get(..line.len() - line.trim_start().len())
        .unwrap_or_default()
}

/// How far the spaces and the comment behind `at` go.
#[must_use = "only reads the text"]
pub fn comment_length(text: &str, at: usize) -> usize {
    let line = text
        .get(at..)
        .and_then(|rest| rest.split('\n').next())
        .unwrap_or_default();

    if line.trim().is_empty() || line.trim_start().starts_with('#') {
        line.len()
    } else {
        0
    }
}

#[must_use = "only reads the node"]
pub fn range_of(node: &rnix::SyntaxNode) -> Range<usize> {
    node.text_range().into()
}
