use drakeflake_render::render_attr_name;
use serde_json::{Value, json};

use super::declare::restart_units;
use crate::hub::{Capabilities, Declared};

/// What a new secret can name, for the dialogs. `declared` is `None` until the system is evaluated.
pub fn host_json(declared: Option<&Declared>, can: Capabilities) -> Value {
    let nothing = Declared::default();
    let host = declared.unwrap_or(&nothing);

    json!({
        "known": declared.is_some(),
        "whole_system": can.whole_system(),
        "agenix": host.agenix,
        "scopes": host.scopes.iter().map(|place| &place.scope.user).collect::<Vec<_>>(),
        "users": host.users,
        "groups": host.groups,
        "units": restart_units(host).collect::<Vec<_>>(),
        "passwords": host
            .logins
            .iter()
            .map(|user| format!("users.users.{}.hashedPasswordFile", render_attr_name(user)))
            .collect::<Vec<_>>(),
    })
}
