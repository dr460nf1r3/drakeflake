use std::path::Path;

use drakeflake_flake::SystemKind;

use super::{Generation, canonical, running, specialisations, system_version};

/// The generations of this machine, whichever host is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    pub generations: Vec<Generation>,
    pub of_this_host: bool,
    /// Also known when the running system is no generation, as after "Until reboot".
    pub version: Option<String>,
}

impl Listing {
    #[must_use = "only describes the running system"]
    pub fn running(&self) -> Option<&Generation> {
        self.generations
            .iter()
            .find(|generation| generation.running)
    }
}

pub(in crate::hub) fn running_version(kind: SystemKind) -> Option<String> {
    system_version(&running(kind)?)
}

pub(in crate::hub) fn has_specialisation(system: &Path, running: &Path) -> bool {
    specialisations(system).iter().any(|name| {
        canonical(&system.join("specialisation").join(name)).as_deref() == Some(running)
    })
}
