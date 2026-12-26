use core::time::Duration;

use drakeflake_exec::{Context, Invocation};

use crate::error::UnitsError;
use crate::manager::Manager;
use crate::name::UnitName;

/// Text kept of the end of a log, since a unit decides how much it prints.
pub const MAX_LOG_BYTES: usize = 256 * 1024;
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
const LINES: &str = "200";
/// A unit that rarely writes makes journalctl read through old files.
const TIMEOUT: Duration = Duration::from_secs(30);
const CURSOR: &str = "-- cursor: ";
const NOTHING: &str = "-- No entries --";

/// How the lines of `journalctl` itself start for a user outside `systemd-journal`, `adm` and
/// `wheel`. A log entry starts with its time, so a unit that logs these words does not match.
const NO_ACCESS: [&str; 2] = [
    "No journal files were opened due to insufficient permissions",
    "Hint: You are currently not seeing messages from other users and the system",
];

/// Where a log was read to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor(String);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Cut {
    #[default]
    Whole,
    AtLimit,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entries {
    pub text: String,
    pub cut: Cut,
    /// `None` when nothing new was there.
    pub cursor: Option<Cursor>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Journal {
    Read(Entries),
    /// The user may not read the system journal.
    NoAccess,
}

/// The newest lines, or everything since `after`.
pub fn journal(
    exec: &Context,
    manager: Manager,
    unit: &UnitName,
    after: Option<&Cursor>,
) -> Result<Journal, UnitsError> {
    let of_unit = match manager {
        Manager::System => "--unit",
        Manager::User => "--user-unit",
    };

    let place = after.map_or_else(
        || format!("--lines={LINES}"),
        |Cursor(cursor)| format!("--after-cursor={cursor}"),
    );

    let args = [
        of_unit,
        unit.as_str(),
        &place,
        "--no-pager",
        "--output=short-iso",
        "--show-cursor",
    ];

    let captured = exec
        .run(
            Invocation::new("journalctl", args, TIMEOUT)
                .failure(log::Level::Debug)
                .max_output(MAX_OUTPUT),
        )
        .map_err(UnitsError::Run)?;

    let entries = entries(captured.stdout());

    // Also hinted at when a user without the group reads the log of an own unit.
    if after.is_none() && entries.text.is_empty() && captured.stderr().lines().any(denies_access) {
        return Ok(Journal::NoAccess);
    }

    if captured.success() {
        Ok(Journal::Read(entries))
    } else {
        Err(UnitsError::of(&captured))
    }
}

/// Whether this line of `journalctl` says that the user may not read the journal.
#[must_use = "only reads the line"]
pub fn denies_access(line: &str) -> bool {
    NO_ACCESS.iter().any(|hint| line.starts_with(hint))
}

/// The last whole lines, at most `MAX_LOG_BYTES` of them.
#[must_use = "the text is only cut"]
pub fn capped(text: &str) -> (&str, Cut) {
    if text.len() <= MAX_LOG_BYTES {
        return (text, Cut::Whole);
    }

    let start = text.ceil_char_boundary(text.len() - MAX_LOG_BYTES);
    let (_, tail) = text.split_at(start);
    let whole_lines = tail.split_once('\n').map_or(tail, |(_, rest)| rest);

    (whole_lines, Cut::AtLimit)
}

fn entries(output: &str) -> Entries {
    let output = output.trim_end_matches('\n');
    let (body, last) = output.rsplit_once('\n').unwrap_or(("", output));

    // Only the last line is one of journalctl, since a unit can print the same words.
    let (body, cursor) = last.strip_prefix(CURSOR).map_or((output, None), |cursor| {
        (body, Some(Cursor(cursor.to_owned())))
    });

    let (text, cut) = capped(if body == NOTHING { "" } else { body });

    Entries {
        text: text.to_owned(),
        cut,
        cursor,
    }
}

#[cfg(test)]
mod tests;
