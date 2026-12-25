use drakeflake_closure::System;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

/// Two generations with another git.
pub fn known() -> History {
    let (_runner, exec) = ScriptedRunner::start(|call| {
        Ok(success(if call.has_arg("/generation/1") {
            "/nix/store/a-git-2.50"
        } else {
            "/nix/store/b-git-2.51"
        }))
    });

    let systems = [1, 2]
        .map(|id| System {
            id,
            date: Some(1_750_000_000),
            path: format!("/generation/{id}").into(),
        })
        .into();

    let mut history = History::default();
    let timeline = Timeline::read(&exec, systems).unwrap();
    let reply = history.request.pretend((), Ok(timeline));
    history.arrived(reply);
    history
}
