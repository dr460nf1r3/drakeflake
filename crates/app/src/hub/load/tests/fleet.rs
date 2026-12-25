use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, failure};

use super::*;
use crate::hub::fleet::Reload;

fn request(flake: &str) -> LoadRequest {
    LoadRequest {
        flake: flake.to_owned(),
        preferred_host: Some("box".to_owned()),
        preferred_kind: None,
        managed_setting: None,
        cache_use: CacheUse::Reuse,
    }
}

/// The Fleet page keeps its rows over a reload of the same flake, so a failed load must end them.
#[test]
fn a_failed_load_ends_the_fleet_it_kept() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().to_string_lossy().into_owned();
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: flake has no outputs")));
    let hub = Arc::new(Hub::with_context(exec));
    hub.session()
        .update(|state| state.target = Some(target(&flake, "box")));

    start(&hub, request(&flake));

    let mut seen = Vec::new();
    while !seen.iter().any(|message| {
        matches!(
            message,
            FleetMsg::Absent | FleetMsg::Failed(_) | FleetMsg::Ready(_)
        )
    }) {
        let arrived = hub.mail.fleet.wait_take(Duration::from_secs(10));
        assert!(!arrived.is_empty(), "the fleet never ended after {seen:?}");
        seen.extend(arrived);
    }

    assert!(
        matches!(seen.first(), Some(FleetMsg::Reset(Reload::SameFlake))),
        "{seen:?}"
    );
}
