use drakeflake_closure::Retention;

use super::SystemModel;
use crate::hub::cleanup::{self, CleanupRequest, Optimise};
use crate::hub::{HubError, images, vm};
use crate::models::generations::dev_shells;

impl SystemModel {
    pub(super) fn start_cleanup(
        &mut self,
        keep: i32,
        days: i32,
        keep_shells: bool,
        optimise: bool,
    ) {
        let (Ok(keep), Ok(days)) = (u32::try_from(keep), u32::try_from(days)) else {
            self.hub.log_error(format!(
                "Cannot clean up: keep {keep} and {days} days must not be negative"
            ));
            return;
        };

        let request = CleanupRequest {
            retention: Retention { keep, days },
            shells: dev_shells(keep_shells),
            optimise: if optimise {
                Optimise::Run
            } else {
                Optimise::Skip
            },
        };

        let result = cleanup::clean_up(&self.hub, request)
            .inspect(|()| log::info!("clean-up started: {request:?}"));

        self.show_start(result);
    }

    pub(super) fn start_image_build(&mut self, host: &str, format: String) {
        let result = images::build_image(&self.hub, named(host), format)
            .inspect(|()| log::info!("image build of {host:?} started"));

        self.show_start(result);
    }

    pub(super) fn start_vm_of(&mut self, host: &str) {
        let result = vm::start(&self.hub, named(host));
        self.show_start(result);
    }

    fn show_start(&mut self, result: Result<(), HubError>) {
        self.run_started(result);
        self.state_changed();
    }
}

fn named(host: &str) -> Option<&str> {
    Some(host).filter(|host| !host.is_empty())
}
