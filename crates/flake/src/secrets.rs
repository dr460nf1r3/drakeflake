use drakeflake_exec::LONG_TIMEOUT;
use serde::{Deserialize, Serialize};

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::SECRETS;
use crate::flake_target::Target;
use crate::nix::Nix;

/// A secret sops-nix puts on the system. Its value is never read.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct DeclaredSecret {
    /// The Home Manager user who declares it. `None` for the system.
    pub user: Option<String>,
    pub name: String,
    /// Empty for the whole file.
    pub key: String,
    pub format: String,
    pub path: String,
    /// As Nix sees it, so mostly in the store.
    pub file: String,
}

/// Empty without the sops-nix module.
pub fn declared_secrets(nix: &Nix, target: &Target) -> Result<Vec<DeclaredSecret>, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("sops secrets", LONG_TIMEOUT).apply(SECRETS),
    )
}
