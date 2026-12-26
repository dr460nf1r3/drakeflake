// Hand-written indexing is denied (`indexing_slicing`), so what this catches
// is the slot dispatch that `#[qobject]` generates for slots with several arguments.
#![expect(
    clippy::missing_asserts_for_indexing,
    reason = "qtbridge's generated slot dispatch indexes its argument list"
)]
#![expect(
    clippy::needless_pass_by_value,
    reason = "qtbridge slots receive owned arguments"
)]

pub mod catalog;
pub mod changes;
pub mod checkup;
pub mod config;
pub mod console;
pub mod customise;
pub mod dependencies;
pub mod devshells;
pub mod docs;
mod file_changes;
pub mod fleet;
pub mod functions;
pub mod generations;
pub mod hardware;
pub mod images;
mod impact;
pub mod inputs;
pub mod installed;
pub mod options;
pub mod ownfiles;
pub mod packages;
pub mod persistence;
pub mod pins;
pub mod pulls;
pub mod recipes;
pub mod relay;
pub mod rescue;
pub mod search;
pub mod secrets;
pub mod settings;
pub mod setup;
pub mod system;
pub mod targets;
pub mod tour;
pub mod units;
pub mod upgrade;
mod value_state;
mod vec_model;
pub mod vulnerabilities;

#[cfg(test)]
mod recorded;
#[cfg(test)]
mod test_rng;
#[cfg(test)]
mod tests;

use core::fmt;
use std::ffi::OsString;
use std::path::Path;

use qtbridge::{QListModel, QListModelBase};
use serde::Serialize;

const PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TopResult<Row> {
    pub total: usize,
    pub rows: Vec<Row>,
}

#[derive(Debug)]
enum OpenFolderError {
    NoFolder,
    Opener(crate::hub::terminal::LaunchError),
}

impl<Row> TopResult<Row> {
    #[must_use = "the result is only built"]
    pub const fn empty() -> Self {
        Self {
            total: 0,
            rows: Vec::new(),
        }
    }
}

impl fmt::Display for OpenFolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder => f.write_str("There is no folder to open"),
            Self::Opener(error) => error.fmt(f),
        }
    }
}

/// `Display` shows the opener's message, so its cause comes next in the chain.
impl core::error::Error for OpenFolderError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoFolder => None,
            Self::Opener(error) => error.source(),
        }
    }
}

/// A reset makes every view recreate all delegates, which is slow on every keystroke.
fn replace_rows<M>(model: &mut M, rows: Vec<<M as QListModel>::Item>)
where
    M: QListModelBase,
    <M as QListModel>::Item: PartialEq,
{
    let mut incoming = rows.into_iter();

    for position in 0..model.len() {
        let Some(row) = incoming.next() else {
            while model.len() > position {
                model.pop();
            }

            return;
        };

        if model.get(position) != Some(&row) {
            model.set(position, row);
        }
    }

    for row in incoming {
        model.push(row);
    }
}

#[must_use = "the clamped count is the only result"]
fn count_i32(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

#[must_use = "the shortened line is the only result"]
fn one_line(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");

    if flat.chars().nth(max).is_none() {
        return flat;
    }

    let mut cut: String = flat.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

fn open_folder(folder: &Path) -> Result<(), OpenFolderError> {
    if folder.as_os_str().is_empty() {
        return Err(OpenFolderError::NoFolder);
    }

    crate::hub::terminal::spawn_detached(&opener_command(folder)).map_err(OpenFolderError::Opener)
}

/// Absolute, so a folder named `-something` is not read as a flag. `xdg-open` knows no `--`.
fn opener_command(folder: &Path) -> [OsString; 2] {
    let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());

    [
        OsString::from(crate::hub::terminal::OPENER),
        folder.into_os_string(),
    ]
}
