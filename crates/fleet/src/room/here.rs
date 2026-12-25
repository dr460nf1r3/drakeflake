use std::collections::BTreeSet;
use std::path::Path;

use super::built::boot_parts;
use super::{BuiltSystem, NodeRoom};

impl NodeRoom {
    /// This machine, once `built` is in its store. `run` is the folder with the links to its systems.
    #[must_use = "only reads the links"]
    pub fn here(run: &Path, boot_free: Option<u64>, built: &BuiltSystem) -> Self {
        let is_missing = |path: &str| matches!(Path::new(path).try_exists(), Ok(false));

        Self {
            nix_free: None,
            boot_free,
            booted: boot_parts(&run.join("booted-system")),
            running: boot_parts(&run.join("current-system")),
            closure: BTreeSet::new(),
            missing: built
                .sources
                .iter()
                .map(|source| source.path.clone())
                .filter(|path| is_missing(path))
                .collect(),
        }
    }
}
