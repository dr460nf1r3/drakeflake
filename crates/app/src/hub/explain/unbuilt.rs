use std::sync::Mutex;

use drakeflake_flake::Target;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedState;

use crate::hub::{impact, lock};

/// The settings before the first save that has not been built since.
#[derive(Default)]
pub struct Unbuilt(Mutex<Option<(Target, ManagedState)>>);

impl Unbuilt {
    pub fn note_saved(&self, target: &Target, before: ManagedState) {
        let mut kept = lock(&self.0);

        if kept.as_ref().is_none_or(|(of, _)| of != target) {
            *kept = Some((target.clone(), before));
        }
    }

    pub fn note_built(&self) {
        *lock(&self.0) = None;
    }

    pub fn options(&self, target: &Target, plan: &ManagedState) -> Vec<OptionName> {
        lock(&self.0)
            .as_ref()
            .filter(|(of, _)| of == target)
            .map(|(_, before)| impact::changed_options(before, plan))
            .unwrap_or_default()
    }
}
