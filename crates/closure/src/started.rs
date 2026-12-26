//! Whether the machine started an older generation than the default one.

use std::io;
use std::path::{Path, PathBuf};

use drakeflake_fs::DirsError;

use crate::generations::{generations_of, number, selected_in};
use crate::links::Link;

/// The machine started a generation from before the default one, and still runs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlderStart {
    pub generation: u32,
    pub system: PathBuf,
    pub default_generation: u32,
    pub default_system: PathBuf,
}

impl OlderStart {
    /// Every path is read below `root`, which is `/` for this machine.
    #[must_use = "only reads links and times"]
    pub fn read(root: &Path) -> Option<Self> {
        let booted = root.join("run/booted-system").canonicalize().ok()?;
        let running = root.join("run/current-system").canonicalize().ok()?;
        let profile = system_profile(root);
        let default_system = profile.canonicalize().ok()?;

        // A default that was set after the start is a switch, or waits for the next one.
        let set = Link::new(profile.clone(), String::new()).modified?;
        if set >= started_at(root)? || belongs_to(&booted, &default_system) {
            return None;
        }

        let default_generation = selected_in(&profile)?;
        let (generation, system) = generations_of(&profile).iter().find_map(|link| {
            let id = number(link).filter(|id| *id < default_generation)?;
            let system = link.path.canonicalize().ok()?;
            belongs_to(&booted, &system).then_some((id, system))
        })?;

        belongs_to(&running, &system).then_some(Self {
            generation,
            system,
            default_generation,
            default_system,
        })
    }

    /// Whether this user was already asked about these two systems.
    #[must_use = "only reads the state"]
    pub fn was_asked(&self) -> bool {
        asked_path().is_ok_and(|file| self.was_asked_in(&file))
    }

    pub fn remember_asked(&self) {
        let saved = asked_path()
            .map_err(io::Error::other)
            .and_then(|file| self.remember_asked_in(&file));

        if let Err(error) = saved {
            log::warn!("the question about the older generation comes again: {error}");
        }
    }

    fn was_asked_in(&self, file: &Path) -> bool {
        std::fs::read_to_string(file).is_ok_and(|asked| asked.trim_end() == self.pair())
    }

    fn remember_asked_in(&self, file: &Path) -> io::Result<()> {
        drakeflake_fs::atomic_write(file, &self.pair())
    }

    fn pair(&self) -> String {
        format!(
            "{}\n{}",
            self.system.display(),
            self.default_system.display()
        )
    }
}

/// The link to the default system of the machine below `root`.
#[must_use = "only names the link"]
pub fn system_profile(root: &Path) -> PathBuf {
    root.join("nix/var/nix/profiles/system")
}

fn asked_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::state_dir()?.join("rescue-asked"))
}

/// Seconds since the epoch.
fn started_at(root: &Path) -> Option<u64> {
    std::fs::read_to_string(root.join("proc/stat"))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()
}

/// A boot entry of a specialisation starts a system of its own, which no generation links to.
fn belongs_to(found: &Path, system: &Path) -> bool {
    found == system
        || system
            .join("specialisation")
            .read_dir()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .any(|special| {
                special
                    .path()
                    .canonicalize()
                    .is_ok_and(|path| path == found)
            })
}

#[cfg(test)]
mod tests;
