use core::time::Duration;

use drakeflake_exec::Context;
use drakeflake_flake::SystemKind;
use drakeflake_units::{Health, Manager};

use super::{UnitKey, UnitsMsg};
use crate::hub::Mode;
use crate::hub::job::Job;
use crate::hub::launch::launch;
use crate::hub::operations::{Exclusive, Outcome};

/// A service that crashes at its start is often tried a few times before systemd gives up.
const LATE: Duration = Duration::from_secs(10);

/// What each systemd said at one moment. A user without a login session has none.
#[derive(Clone)]
struct Moment(Vec<(Manager, Health)>);

impl Moment {
    fn read(exec: &Context) -> Self {
        Self(
            [Manager::System, Manager::User]
                .into_iter()
                .filter_map(|manager| {
                    Health::read(exec, manager)
                        .inspect_err(|error| log::debug!("units not compared: {error}"))
                        .ok()
                        .map(|health| (manager, health))
                })
                .collect(),
        )
    }

    fn of(&self, manager: Manager) -> Option<&Health> {
        self.0
            .iter()
            .find(|(found, _)| *found == manager)
            .map(|(_, health)| health)
    }

    /// Only a systemd that answered each time can tell what is new.
    fn new_failures(&self, before: &Self, end: &Self) -> Vec<UnitKey> {
        self.0
            .iter()
            .filter_map(|(manager, now)| {
                let failed = now.new_failures(before.of(*manager)?, end.of(*manager)?);
                Some(failed.into_iter().map(|name| UnitKey {
                    manager: *manager,
                    name,
                }))
            })
            .flatten()
            .collect()
    }
}

impl Exclusive {
    /// Runs what switches to another system and tells which units fail since.
    pub(in crate::hub) fn watching_units(
        &self,
        mode: Mode,
        activate: impl FnOnce() -> Outcome,
    ) -> Outcome {
        self.watching_units_of(SystemKind::native(), mode, activate)
    }

    fn watching_units_of(
        &self,
        system: SystemKind,
        mode: Mode,
        activate: impl FnOnce() -> Outcome,
    ) -> Outcome {
        let changes_units = matches!(mode, Mode::Switch | Mode::Test | Mode::Guard);

        if !changes_units || system == SystemKind::Darwin {
            return activate();
        }

        self.mail().units.post(UnitsMsg::NewFailures(Vec::new()));

        let before = Moment::read(self.nix().context());
        let outcome = activate();

        // Nobody gave the rights. The safety timer also ends like this, after a switch.
        if outcome == Outcome::Cancelled && !self.is_cancelled() && mode != Mode::Guard {
            return outcome;
        }

        let end = Moment::read(self.nix().context());
        let failed = end.new_failures(&before, &end);
        let has_switched = outcome.is_success() || !failed.is_empty();

        self.mail().units.post(UnitsMsg::NewFailures(failed));

        if has_switched {
            self.look_again(before, end);
        }

        outcome
    }

    fn look_again(&self, before: Moment, end: Moment) {
        let job = Job::of_nothing(self.hub());

        launch(self.hub(), "late-units", move |hub| {
            std::thread::sleep(LATE);

            // The next run compares on its own.
            if hub.is_busy() {
                return;
            }

            let late = Moment::read(job.nix.context());
            let failed = late.new_failures(&before, &end);

            job.post(|mail| mail.units.post(UnitsMsg::NewFailures(failed)));
        });
    }
}

#[cfg(test)]
mod tests;
