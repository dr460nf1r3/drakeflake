use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use drakeflake_plan::{ManagedState, StateError, has_generated_header};
use log::debug;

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
                state.packages.len() + state.pinned.len()
            );
            Ok(state)
        }
        None if text.trim().is_empty() => Ok(ManagedState::default()),
        None => Err(StateError::NotGenerated(path.to_path_buf())),
    }
}
