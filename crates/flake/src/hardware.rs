use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_hardware::Configured;

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::HARDWARE;
use crate::flake_target::Target;
use crate::nix::Nix;

pub fn configured_hardware(nix: &Nix, target: &Target) -> Result<Configured, FlakeError> {
    target.eval_json(nix, &Query::new("hardware", LONG_TIMEOUT).apply(HARDWARE))
}
