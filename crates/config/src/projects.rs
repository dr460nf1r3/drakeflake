use serde::{Deserialize, Serialize};

/// The project folders of the Dev Shells page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Projects {
    pub folders: Vec<String>,
}

impl Projects {
    #[must_use = "only looks the folder up"]
    pub fn has(&self, folder: &str) -> bool {
        self.folders.iter().any(|known| known == folder)
    }

    pub fn add(&mut self, folder: &str) {
        if !self.has(folder) {
            self.folders.push(folder.to_owned());
        }
    }

    pub fn remove(&mut self, folder: &str) {
        self.folders.retain(|known| known != folder);
    }
}

#[cfg(test)]
mod tests;
