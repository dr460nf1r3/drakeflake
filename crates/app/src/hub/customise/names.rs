use std::collections::BTreeSet;

use drakeflake_state::{CustomScope, ManagedState};

/// The customised packages, as the history and the commit message name them.
pub fn customised(state: &ManagedState) -> BTreeSet<String> {
    state
        .customised
        .iter()
        .map(|(attr, custom)| match custom.scope {
            CustomScope::Package => format!("customised package {attr}"),
            CustomScope::Overlay => format!("customised package {attr} everywhere"),
        })
        .collect()
}

/// Those that both have, with other changes.
pub fn recustomised(before: &ManagedState, after: &ManagedState) -> Vec<String> {
    after
        .customised
        .iter()
        .filter(|(attr, custom)| {
            before
                .customised
                .get(*attr)
                .is_some_and(|old| old != *custom && old.scope == custom.scope)
        })
        .map(|(attr, _)| format!("customised package {attr}"))
        .collect()
}
