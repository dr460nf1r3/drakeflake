use serde_json::{Value, json};

use crate::hub::HomeConflict;

/// What Home Manager found in the way of its files in the last run.
#[derive(Debug, Default)]
pub struct Conflicts {
    files: Vec<String>,
    /// A backup is never overwritten, so another try would end the same way.
    backups: Vec<String>,
    /// Another try ends the same way for these too.
    links: Vec<String>,
}

impl Conflicts {
    pub fn add(&mut self, conflict: HomeConflict) {
        let (list, path) = match conflict {
            HomeConflict::InTheWay(path) => (&mut self.files, path),
            HomeConflict::BackupExists(path) => (&mut self.backups, path),
            HomeConflict::LinkInTheWay(path) => (&mut self.links, path),
        };

        if !list.contains(&path) {
            list.push(path);
        }
    }

    #[must_use = "the JSON is only built"]
    pub fn json(&self) -> Value {
        json!({ "files": self.files, "backups": self.backups, "links": self.links })
    }
}
