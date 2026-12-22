use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use super::{Folder, Missing, Trusted, open_dir};

/// One descriptor per folder, so a plan near `MAX_PLAN_FILES` stays far below the soft fd limit.
#[derive(Default)]
pub struct Folders {
    open: HashMap<PathBuf, Folder>,
}

impl Folders {
    /// The first use walks and checks the folder. Later uses share its descriptor.
    pub fn open(&mut self, dir: &Path, missing: Missing, trusted: Trusted) -> io::Result<Folder> {
        if let Some(folder) = self.open.get(dir) {
            return Ok(folder.clone());
        }

        let folder = open_dir(dir, missing, trusted)?;
        self.open.insert(dir.to_path_buf(), folder.clone());

        Ok(folder)
    }
}
