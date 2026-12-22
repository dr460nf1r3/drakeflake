use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

use drakeflake_render::OptionName;
use drakeflake_store::ValueSnapshot;

use crate::hub::editor::Location;
use crate::hub::lock;

pub type Locations = HashMap<OptionName, Vec<Location>>;

/// Every option view gets the same snapshot, so its files are read once and the result is shared.
#[derive(Default)]
pub struct Located {
    entries: Mutex<Vec<Entry>>,
}

struct Entry {
    snapshot: Weak<ValueSnapshot>,
    flake_dir: Option<PathBuf>,
    locations: Arc<Locations>,
}

impl Located {
    /// Holds the lock while locating, so a view asking meanwhile waits for the result instead of reading again.
    pub fn get_or_locate(
        &self,
        snapshot: &Arc<ValueSnapshot>,
        flake_dir: Option<&Path>,
        locate: impl FnOnce() -> Locations,
    ) -> Arc<Locations> {
        let mut entries = lock(&self.entries);
        entries.retain(|entry| entry.snapshot.strong_count() > 0);

        if let Some(entry) = entries.iter().find(|entry| {
            core::ptr::eq(entry.snapshot.as_ptr(), Arc::as_ptr(snapshot))
                && entry.flake_dir.as_deref() == flake_dir
        }) {
            return Arc::clone(&entry.locations);
        }

        let locations = Arc::new(locate());
        entries.push(Entry {
            snapshot: Arc::downgrade(snapshot),
            flake_dir: flake_dir.map(Path::to_path_buf),
            locations: Arc::clone(&locations),
        });

        locations
    }
}

#[cfg(test)]
mod tests;
