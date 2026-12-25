use serde_json::{Value, json};

use crate::hub::changeset::FileChange;

/// A page cannot show more in a useful way.
const DIFF_LINES: usize = 400;

pub fn change_row(change: &FileChange) -> Value {
    let lines: Vec<&str> = change.diff.lines().take(DIFF_LINES).collect();

    json!({
        "file": change.file,
        "diff": lines.join("\n"),
        "more": change.diff.lines().count() - lines.len(),
    })
}

pub fn change_rows<'a>(changes: impl Iterator<Item = &'a FileChange>) -> Value {
    changes.map(change_row).collect()
}

#[cfg(test)]
mod tests;
