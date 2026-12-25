use core::error::Error;
use core::fmt;
use std::path::PathBuf;

use drakeflake_state::StateError;

/// A file of a write plan whose settings could not be loaded again.
#[derive(Debug)]
pub struct UnreadableState {
    pub path: PathBuf,
    pub source: StateError,
}

impl fmt::Display for UnreadableState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot write the settings: {}: {}",
            self.path.display(),
            self.source
        )
    }
}

impl Error for UnreadableState {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}
