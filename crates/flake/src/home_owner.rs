//! For whom a Home Manager configuration is written.

use std::path::Path;

use drakeflake_exec::SHORT_TIMEOUT;
use serde::{Deserialize, Serialize};

use crate::command::Query;
use crate::error::FlakeError;
use crate::flake_target::Target;
use crate::nix::Nix;

const OWNER: &str = "home: { user = home.config.home.username; folder = home.config.home.homeDirectory; platform = home.pkgs.stdenv.hostPlatform.system; }";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeOwner {
    pub user: String,
    pub folder: String,
    pub platform: String,
}

impl HomeOwner {
    /// The same questions the activation script of Home Manager asks, and whether it can run at all.
    #[must_use = "only compares the owner"]
    pub fn is(&self, user: Option<&str>, home: Option<&Path>) -> bool {
        user == Some(self.user.as_str())
            && home == Some(Path::new(&self.folder))
            && self.platform == this_platform()
    }
}

pub fn home_owner(nix: &Nix, target: &Target) -> Result<HomeOwner, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("owner of the home", SHORT_TIMEOUT).apply(OWNER),
    )
}

fn this_platform() -> String {
    let system = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        std::env::consts::OS
    };

    format!("{}-{system}", std::env::consts::ARCH)
}

#[cfg(test)]
mod tests;
