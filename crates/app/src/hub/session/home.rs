use drakeflake_flake::Target;

use super::Session;
use crate::hub::home_place::HomePlace;
use crate::hub::ids::LoadGeneration;
use crate::hub::lock;
use crate::hub::system::HomeAttempt;

#[derive(Debug, Clone, Default)]
pub struct HomeState {
    pub place: HomePlace,
    pub attempt: Option<HomeAttempt>,
}

impl Session {
    pub fn home_place(&self) -> HomePlace {
        lock(&self.state).home.place
    }

    /// Together, since the place of the last home would offer to switch to the one of someone else.
    pub fn store_target_if_current(
        &self,
        generation: LoadGeneration,
        target: &Target,
        place: HomePlace,
    ) -> bool {
        self.change_if_current(generation, |state| {
            state.target = Some(target.clone());
            state.home.place = place;
        })
        .is_some()
    }

    pub fn home_attempt(&self) -> Option<HomeAttempt> {
        lock(&self.state).home.attempt.clone()
    }

    pub fn set_home_attempt(&self, attempt: Option<HomeAttempt>) {
        lock(&self.state).home.attempt = attempt;
    }
}
