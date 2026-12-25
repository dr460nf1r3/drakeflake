use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use drakeflake_plan::has_generated_header;
use drakeflake_state::{ManagedState, StateError};
use log::debug;

use crate::paths::{read_generated, superseded_entry};

/// A missing or empty file is an empty state, and a file without the header or a state line is refused.
#[must_use = "the loaded state is the only result"]
pub fn load_state(path: &Path) -> Result<ManagedState, StateError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            debug!("no managed file at {} yet", path.display());
            return Ok(ManagedState::default());
        }
        Err(source) => {
            return Err(StateError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    if !text.trim().is_empty() && !has_generated_header(&text) {
        return Err(StateError::NotGenerated(path.to_path_buf()));
    }

    match ManagedState::parse(&text)? {
        Some(state) => {
            debug!(
                "loaded managed state from {}: {} options, {} packages",
                path.display(),
                state.options.len(),
                state.packages.len() + state.pinned.len() + state.customised.len()
            );
            Ok(state)
        }
        None if text.trim().is_empty() => Ok(ManagedState::default()),
        None => Err(StateError::NotGenerated(path.to_path_buf())),
    }
}

/// The state of `entry`. Before the first save after a layout change that is the one of the entry it replaces,
/// so the change carries every setting over. `saved` are the entries of the saved targets.
pub fn load_current_state(entry: &Path, saved: &[PathBuf]) -> Result<ManagedState, StateError> {
    let written = match fs::read_to_string(entry) {
        Ok(text) => !text.trim().is_empty(),
        Err(error) => error.kind() != ErrorKind::NotFound,
    };

    if !written && let Some(old) = superseded_entry(entry, saved) {
        match read_generated(&old) {
            Ok(Some(_)) => return load_state(&old),
            Ok(None) => {}
            Err(source) => return Err(StateError::Read { path: old, source }),
        }
    }

    load_state(entry)
}
