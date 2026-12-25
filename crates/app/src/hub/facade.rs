mod pages;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_config::LayoutConfig;
use drakeflake_exec::CancelToken;
use drakeflake_flake::Target;
use drakeflake_state::ManagedState;
use drakeflake_store::ValueSnapshot;

use super::apply::RenderError;
use super::cleanup::CleanupRequest;
use super::evaluation::Locations;
use super::ids::TargetEpoch;
use super::load::LoadRequest;
use super::values::ValueRequest;
use super::{
    Capabilities, CheckRequest, Hub, HubError, LoadGeneration, Mailboxes, Mode, apply, cleanup,
    commands, editor, flake_search, fleet, functions, generations, home, images, load, lock,
    package_sets, persistence, portal, preview, rebuild, review, scans, setup, target, terminal,
    try_package, vm,
};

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

    /// Drops an answer about a target that was left since `epoch`.
    pub(super) fn post_about_target(&self, epoch: TargetEpoch, post: impl FnOnce(&Mailboxes)) {
        if !self
            .session()
            .post_if_same_target(epoch, || post(self.mail()))
        {
            log::debug!("an answer about the previous target is dropped");
        }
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

    pub fn cancel_apply(&self) {
        if self.operations().cancel() {
            self.log("Cancelling…");
        }
    }
}

impl Hub {
    pub fn start(self: &Arc<Self>, request: LoadRequest) {
        load::start(self, request);
    }

    pub(super) fn restart_load(self: &Arc<Self>) {
        load::restart(self);
    }

    pub fn set_managed(
        self: &Arc<Self>,
        managed_setting: Option<String>,
        hosts: Vec<drakeflake_flake::Host>,
    ) {
        target::set_managed(self, managed_setting, hosts);
    }

    pub fn select_home_user(self: &Arc<Self>, user: String) {
        home::select_user(self, user.into());
    }

    pub fn reload_fleet(self: &Arc<Self>) {
        fleet::reload_fleet(self);
    }

    pub fn check_fleet(self: &Arc<Self>, nodes: Vec<fleet::CheckNode>) -> Result<(), HubError> {
        fleet::check_status(self, nodes)
    }

    pub fn deploy_fleet(self: &Arc<Self>, request: &fleet::DeployRequest) -> Result<(), HubError> {
        fleet::deploy(self, request)
    }

    pub fn review_fleet(self: &Arc<Self>, request: fleet::ReviewRequest) -> Result<(), HubError> {
        fleet::review_deploy(self, request)
    }

    pub fn bootstrap_fleet_node(
        self: &Arc<Self>,
        request: fleet::BootstrapRequest,
    ) -> Result<(), HubError> {
        fleet::bootstrap(self, request)
    }

    pub fn maintain_fleet(self: &Arc<Self>, request: fleet::UpkeepRequest) -> Result<(), HubError> {
        fleet::upkeep(self, request)
    }

    pub fn roll_back_fleet_node(
        self: &Arc<Self>,
        request: fleet::RollbackRequest,
    ) -> Result<(), HubError> {
        fleet::roll_back(self, request)
    }

    /// Opens a terminal that logs in to `node` with ssh, and returns the script it runs.
    pub fn open_fleet_terminal(
        &self,
        node: &drakeflake_fleet::Node,
        local_host: Option<&str>,
    ) -> Result<String, HubError> {
        let user_config = std::env::var_os(drakeflake_fleet::SSH_CONFIG_ENV).map(PathBuf::from);
        let script = fleet::node_terminal_script(node, local_host, user_config.as_deref())
            .map_err(|refusal| HubError::invalid(refusal.to_string()))?;

        terminal::open(&script).map_err(|error| HubError::Library(Box::new(error)))?;
        self.log(format!("Opened a terminal with ssh to {}", node.name));
        Ok(script)
    }

    pub fn read_fleet_journal(self: &Arc<Self>, node: &str, unit: &str) -> Result<(), HubError> {
        fleet::read_journal(self, node, unit)
    }

    pub fn compare_fleet(
        self: &Arc<Self>,
        request: fleet::CompareRequest,
    ) -> Result<CancelToken, HubError> {
        fleet::compare_systems(self, request)
    }

    pub fn request_package_set(self: &Arc<Self>, set: String) {
        package_sets::request_package_set(self, set);
    }
}

impl Hub {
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

    pub fn apply(self: &Arc<Self>, plan: ManagedState, mode: Mode) -> Result<(), HubError> {
        apply::start(self, plan, mode)
    }

    pub fn review_apply(self: &Arc<Self>, plan: ManagedState, mode: Mode) -> Result<(), HubError> {
        review::start(self, plan, mode)
    }

    pub fn restore(self: &Arc<Self>, backup: PathBuf) -> Result<(), HubError> {
        apply::restore(self, backup)
    }

    pub fn rebuild_only(self: &Arc<Self>, mode: Mode) -> Result<(), HubError> {
        rebuild::start(self, mode)
    }

    pub fn update_lock(self: &Arc<Self>, names: Vec<String>) -> Result<(), HubError> {
        lock::update(self, names)
    }

    pub fn generation_action(
        self: &Arc<Self>,
        id: u32,
        action: generations::GenerationAction,
    ) -> Result<(), HubError> {
        generations::act(self, id, action)
    }

    pub fn clean_up(self: &Arc<Self>, request: CleanupRequest) -> Result<(), HubError> {
        cleanup::clean_up(self, request)
    }

    pub fn build_image(
        self: &Arc<Self>,
        host: Option<&str>,
        format: String,
    ) -> Result<(), HubError> {
        images::build_image(self, host, format)
    }

    pub fn start_vm(self: &Arc<Self>, host: Option<&str>) -> Result<(), HubError> {
        vm::start(self, host)
    }

    pub fn track_in_git(self: &Arc<Self>) {
        if let Err(error) = apply::track_in_git(self) {
            self.log_error(error.to_string());
        }
    }

    pub fn load_lock(self: &Arc<Self>, flake: String, upstream: super::Upstream) {
        lock::load(self, flake, upstream);
    }

    pub fn render_plan(
        &self,
        plan: &ManagedState,
    ) -> Result<(PathBuf, drakeflake_file::Rendered), RenderError> {
        apply::render_plan(self.session(), plan)
    }
}

impl Hub {
    pub fn answer(&self, answer: super::Answer) {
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
}

impl Hub {
    pub fn load_functions(self: &Arc<Self>) {
        functions::load_functions(self);
    }

    pub fn search_flake(self: &Arc<Self>, query: String) {
        flake_search::search_flake(self, query);
    }

    pub fn pick(self: &Arc<Self>, request: portal::PickRequest) {
        portal::pick(self, request);
    }

    pub fn save_image(self: &Arc<Self>, file: PathBuf, destination: PathBuf) {
        images::save_image(self, file, destination);
    }

    pub fn start_image(self: &Arc<Self>, file: PathBuf, format: String) {
        images::start_image(self, file, format);
    }

    pub fn load_image_formats(self: &Arc<Self>, host: Option<String>) {
        images::load_image_formats(self, host);
    }

    pub fn find_command(self: &Arc<Self>, command: String) {
        commands::find_command(self, command);
    }

    pub fn download_command_index(self: &Arc<Self>) {
        commands::download_command_index(self);
    }

    pub fn load_persistence(self: &Arc<Self>) {
        persistence::load_persistence(self);
    }

    pub fn scan_ephemeral(self: &Arc<Self>, subvolume: Option<String>) {
        persistence::scan_ephemeral(self, subvolume);
    }

    pub fn try_package(self: &Arc<Self>, attr: String) -> Result<(), HubError> {
        try_package::try_package(self, attr)
    }

    pub fn request_check(self: &Arc<Self>, request: CheckRequest) {
        self.evaluation().checks().ask(self, request);
    }

    pub fn request_package(self: &Arc<Self>, attr: drakeflake_render::PackageAttr) {
        self.evaluation().packages().ask(self, attr);
    }

    pub fn check_packages(self: &Arc<Self>, attrs: Vec<drakeflake_render::PackageAttr>) {
        self.evaluation().policies().ask(self, attrs);
    }

    pub fn request_value(self: &Arc<Self>, name: drakeflake_render::OptionName) {
        let epoch = self.session().home_epoch();
        self.evaluation()
            .values()
            .ask(self, ValueRequest { epoch, name });
    }

    pub fn preview_update(self: &Arc<Self>, number: super::PreviewNumber) {
        preview::start(self, number);
    }

    pub fn load_generations(self: &Arc<Self>) {
        scans::load_generations(self);
    }

    pub fn load_timeline(self: &Arc<Self>) {
        scans::load_timeline(self);
    }

    pub fn load_usage(self: &Arc<Self>) {
        scans::load_usage(self);
    }

    pub fn load_history(self: &Arc<Self>) {
        scans::load_history(self);
    }

    pub fn scan_flakes(self: &Arc<Self>) {
        setup::scan_flakes(self);
    }

    pub fn check_import(self: &Arc<Self>) {
        setup::check_import(self);
    }
}
