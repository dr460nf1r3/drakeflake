use drakeflake_exec::LONG_TIMEOUT;
use serde::{Deserialize, Serialize};

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::SECRETS;
use crate::flake_target::Target;
use crate::nix::Nix;

/// A secret sops-nix puts on the system. Its value is never read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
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
    /// Empty when nobody sets it.
    pub owner: String,
    pub group: String,
    pub mode: String,
}

/// Where a sops module is loaded, and what a secret gets there without a value of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SopsScope {
    /// `None` for the system.
    pub user: Option<String>,
    /// As Nix sees it. Empty when nobody sets one.
    pub file: String,
    pub format: String,
    /// `None` for the name of the secret.
    pub key: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Secrets {
    pub secrets: Vec<DeclaredSecret>,
    /// Empty without the sops-nix module.
    pub scopes: Vec<SopsScope>,
    pub users: Vec<String>,
    /// The users who log in.
    pub logins: Vec<String>,
    pub groups: Vec<String>,
    pub services: Vec<String>,
    /// The host has the module of agenix.
    pub agenix: bool,
}

pub fn secrets(nix: &Nix, target: &Target) -> Result<Secrets, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("sops secrets", LONG_TIMEOUT).apply(SECRETS),
    )
}
