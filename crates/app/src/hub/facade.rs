use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_config::LayoutConfig;
use drakeflake_flake::Target;
use drakeflake_render::{OptionName, PackageAttr, UserName};
use drakeflake_state::ManagedState;
use drakeflake_store::ValueSnapshot;

use super::apply::RenderError;
use super::evaluation::Locations;
use super::values::ValueRequest;
use super::{Answer, Capabilities, CheckRequest, Hub, HubError, LoadGeneration, apply, editor};

impl Hub {
    pub fn log(&self, line: impl Into<String>) {
        self.console().log(line);
    }

    pub fn log_warn(&self, line: impl Into<String>) {
        self.console().warn(line);
    }

    pub fn log_error(&self, line: impl Into<String>) {
        self.console().error(line);
    }

    pub fn target(&self) -> Option<Target> {
        self.session().target()
    }

    /// The selected user of Home Manager.
    pub fn home_user(&self) -> Option<UserName> {
        self.session().home_user()
    }

    pub fn capabilities(&self) -> Capabilities {
        Capabilities::selected(self.session())
    }

    /// Reads the option sources of `snapshot` once for all option views.
    pub fn locate_options(
        &self,
        snapshot: &Arc<ValueSnapshot>,
        flake_dir: Option<&Path>,
    ) -> Arc<Locations> {
        self.evaluation()
            .located()
            .get_or_locate(snapshot, flake_dir, || {
                editor::locate_all(snapshot, flake_dir)
            })
    }

    pub fn is_current(&self, generation: LoadGeneration) -> bool {
        self.session().is_current(generation)
    }

    pub fn set_layout(&self, layout: LayoutConfig) {
        self.session().set_layout(layout);
    }

    pub fn set_fleet_settings(&self, fleet: drakeflake_config::Fleet) {
        self.session().set_fleet_settings(fleet);
    }

    pub fn set_saved_targets(&self, targets: &drakeflake_config::Targets) {
        self.session()
            .set_saved_targets(targets.iter().map(|target| target.nix.clone()).collect());
    }

    pub fn set_auto_commit(&self, enabled: bool) {
        self.session().set_auto_commit(enabled);
    }

    pub fn managed_file(&self) -> Result<PathBuf, HubError> {
        self.session().managed_file()
    }

    pub fn is_busy(&self) -> bool {
        self.operations().is_running()
    }

    /// Without a saved host the target used the one of this machine.
    pub fn forget_cache(self: &Arc<Self>, target: drakeflake_config::Nix) {
        self.spawn_background("forget-cache", move |hub, nix| {
            let flake = drakeflake_flake::normalize_flake(&target.flake_path);

            let hosts = target.host.map_or_else(
                || {
                    let local = drakeflake_flake::local_hostname(nix.context());
                    let homes = drakeflake_flake::local_home_names(nix.context(), local.as_deref());

                    local
                        .into_iter()
                        .chain(homes)
                        .map(drakeflake_render::HostName::from)
                        .collect()
                },
                |host| vec![host],
            );

            for host in &hosts {
                hub.caches.forget(&flake, host);
            }
        });
    }

    #[cfg(test)]
    pub fn cache_of(&self, target: &Target) -> drakeflake_evaluate::Cache {
        self.caches.for_target(target)
    }

    pub fn cancel_apply(&self) {
        if self.operations().cancel() {
            self.log("Cancelling…");
        }
    }

    pub fn set_staged_plan(&self, plan: ManagedState) {
        self.session().set_staged_plan(plan);
    }

    pub fn set_unsaved_changes(&self, count: usize) {
        self.session().set_unsaved_changes(count);
    }

    pub fn staged_plan(&self) -> Arc<ManagedState> {
        self.session().staged_plan()
    }

    pub fn unsaved_changes(&self) -> usize {
        self.session().unsaved_changes()
    }

    pub fn render_plan(
        &self,
        plan: &ManagedState,
    ) -> Result<(PathBuf, drakeflake_file::Rendered), RenderError> {
        apply::render_plan(self.session(), plan)
    }
    pub fn answer(&self, answer: Answer) {
        self.operations().pty().answer(&self.mail().console, answer);
    }

    pub fn answer_secret(&self, secret: &str) {
        self.operations()
            .pty()
            .answer_secret(&self.mail().console, secret);
    }

    pub fn set_terminal_size(&self, columns: u16, rows: u16) {
        self.operations().pty().set_size(columns, rows);
    }

    pub fn request_check(self: &Arc<Self>, request: CheckRequest) {
        self.evaluation().checks().ask(self, request);
    }

    pub fn request_package(self: &Arc<Self>, attr: PackageAttr) {
        self.evaluation().packages().ask(self, attr);
    }

    pub fn check_packages(self: &Arc<Self>, attrs: Vec<PackageAttr>) {
        self.evaluation().policies().ask(self, attrs);
    }

    pub fn request_value(self: &Arc<Self>, name: OptionName) {
        let epoch = self.session().home_epoch();
        self.evaluation()
            .values()
            .ask(self, ValueRequest { epoch, name });
    }
}
