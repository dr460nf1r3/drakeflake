use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_caches::{CacheAddress, CachixName};
use drakeflake_catalog::Languages;
use drakeflake_checkup::Fix;
use drakeflake_closure::{Closure, Store};
use drakeflake_exec::CancelToken;
use drakeflake_flake::FlakeReference;
use drakeflake_render::{OptionName, PackageAttr};
use drakeflake_state::{Customisation, ManagedState, Origin};

use crate::hub::changeset::ChangeSet;
use crate::hub::entries::{self, EntryList};
use crate::hub::ownfiles::OwnOption;
use crate::hub::{
    CustomiseNumber, EvalError, Hub, HubError, Mailboxes, Mode, PlanNumber, caches, catalog,
    checkup, comparison, customise, gitsync, guided, impact, installed, keepers, ownfiles, pins,
    pulls, secrets, system, upgrade, vulnerabilities,
};

impl Hub {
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
    pub fn cache_of(&self, target: &drakeflake_flake::Target) -> drakeflake_evaluate::Cache {
        self.caches.for_target(target)
    }

    pub fn load_entries(
        self: &Arc<Self>,
        parent: OptionName,
        answer: impl FnOnce(&Mailboxes, OptionName, Result<EntryList, EvalError>) + Send + 'static,
    ) {
        entries::load(self, parent, answer);
    }

    pub fn load_installed(self: &Arc<Self>, known: Vec<PathBuf>) {
        installed::load(self, known);
    }

    pub fn load_builds(self: &Arc<Self>, closure: Arc<Closure>) {
        installed::load_builds(self, closure);
    }

    pub fn show_build_log(self: &Arc<Self>, path: &str) -> Result<(), HubError> {
        installed::show_build_log(self, path)
    }

    pub fn load_by_hand(self: &Arc<Self>) {
        installed::load_by_hand(self);
    }

    pub fn remove_by_hand(
        self: &Arc<Self>,
        package: drakeflake_closure::ByHand,
    ) -> Result<(), HubError> {
        installed::remove_by_hand(self, package)
    }

    pub fn load_keepers(self: &Arc<Self>, known: Option<Arc<Store>>) {
        keepers::load(self, known);
    }

    pub fn change_links(self: &Arc<Self>, change: keepers::LinkChange, known: Arc<Store>) {
        keepers::change(self, change, known);
    }

    pub fn load_revisions(self: &Arc<Self>) {
        comparison::load_revisions(self);
    }

    pub fn compare_settings(
        self: &Arc<Self>,
        from: comparison::Side,
        to: comparison::Side,
    ) -> CancelToken {
        comparison::start(self, from, to)
    }

    pub fn guided_start(self: &Arc<Self>) -> Result<(), HubError> {
        guided::prepare(self)
    }

    pub fn guided_apply(self: &Arc<Self>, mode: Mode) -> Result<(), HubError> {
        guided::apply(self, mode)
    }

    pub fn put_lock_back(self: &Arc<Self>, change: guided::LockChange) -> Result<(), HubError> {
        guided::put_back(self, change)
    }

    pub fn retry_with_backups(self: &Arc<Self>) -> Result<(), HubError> {
        system::retry_with_backups(self)
    }

    pub fn check_impact(self: &Arc<Self>, plan: ManagedState) -> Result<(), HubError> {
        impact::start(self, plan)
    }

    pub fn load_catalog(self: &Arc<Self>, languages: Languages) {
        catalog::load(self, languages);
    }

    pub fn download_catalog(self: &Arc<Self>, languages: Languages) {
        catalog::download(self, languages);
    }

    pub fn look_for_newer_catalog(self: &Arc<Self>) {
        catalog::look_for_newer(self);
    }

    pub fn load_git(self: &Arc<Self>) {
        gitsync::load(self);
    }

    pub fn fetch_git(self: &Arc<Self>) -> Result<(), HubError> {
        gitsync::fetch(self)
    }

    pub fn pull_git(self: &Arc<Self>) -> Result<(), HubError> {
        gitsync::pull(self)
    }

    pub fn check_flake(self: &Arc<Self>) -> CancelToken {
        checkup::check(self)
    }

    pub fn plan_fixes(
        self: &Arc<Self>,
        number: PlanNumber,
        fixes: Vec<(String, Fix)>,
    ) -> CancelToken {
        checkup::plan(self, number, fixes)
    }

    pub fn find_useless_settings(self: &Arc<Self>) -> CancelToken {
        checkup::useless::find(self)
    }

    pub fn apply_fixes(self: &Arc<Self>, set: ChangeSet) -> Result<(), HubError> {
        checkup::apply(self, set)
    }

    pub fn look_at_own_files(self: &Arc<Self>, option: OwnOption, files: Vec<PathBuf>) {
        ownfiles::look_for_adoption(self, option.clone(), files.clone());
        ownfiles::look(self, option, files);
    }

    pub fn look_at_own_entries(self: &Arc<Self>, key: String, entries: Vec<ownfiles::OwnEntry>) {
        ownfiles::look_at_entries(self, key, entries);
    }

    pub fn list_own_files(self: &Arc<Self>, option: OptionName) -> CancelToken {
        ownfiles::list_targets(self, option)
    }

    pub fn list_places(self: &Arc<Self>, placement: ownfiles::Placement) -> CancelToken {
        ownfiles::list_places(self, placement)
    }

    pub fn look_for_lists(self: &Arc<Self>, query: ownfiles::ListQuery) -> CancelToken {
        ownfiles::look_for_lists(self, query)
    }

    pub fn plan_own_files(
        self: &Arc<Self>,
        number: PlanNumber,
        request: ownfiles::Request,
    ) -> CancelToken {
        ownfiles::plan(self, number, request)
    }

    pub fn write_own_files(
        self: &Arc<Self>,
        set: ChangeSet,
        direction: ownfiles::Direction,
    ) -> Result<(), HubError> {
        ownfiles::write(self, set, direction)
    }

    pub fn look_up_flake(self: &Arc<Self>, reference: FlakeReference) -> CancelToken {
        checkup::inputs::look_up(self, reference)
    }

    pub fn plan_input(self: &Arc<Self>, request: checkup::inputs::InputRequest) -> CancelToken {
        checkup::inputs::plan_new(self, request)
    }

    pub fn plan_input_removal(self: &Arc<Self>, name: String) -> CancelToken {
        checkup::inputs::plan_removal(self, name)
    }

    pub fn change_inputs(
        self: &Arc<Self>,
        plan: checkup::inputs::InputPlan,
    ) -> Result<(), HubError> {
        checkup::inputs::apply(self, plan)
    }

    pub fn load_caches(self: &Arc<Self>) {
        caches::load(self);
    }

    pub fn test_cache(self: &Arc<Self>, address: CacheAddress) {
        caches::test(self, address);
    }

    pub fn look_up_cachix(self: &Arc<Self>, name: CachixName) {
        caches::look_up(self, name);
    }

    pub fn who_has(
        self: &Arc<Self>,
        wanted: caches::Wanted,
        known: Option<Vec<String>>,
    ) -> CancelToken {
        caches::who_has(self, wanted, known)
    }

    pub fn load_vulnerabilities(self: &Arc<Self>) {
        vulnerabilities::load(self);
    }

    pub fn scan_vulnerabilities(self: &Arc<Self>) -> CancelToken {
        vulnerabilities::scan(self)
    }

    pub fn hide_vulnerability(self: &Arc<Self>, entry: drakeflake_vulnix::PackageCve, hide: bool) {
        vulnerabilities::set_hidden(self, entry, hide);
    }

    pub fn load_upgrade(self: &Arc<Self>) {
        upgrade::load(self);
    }

    pub fn check_upgrade(self: &Arc<Self>, basis: upgrade::Basis) -> CancelToken {
        upgrade::check(self, basis)
    }

    pub fn load_pulls(self: &Arc<Self>) {
        pulls::load(self);
    }

    pub fn check_pulls(self: &Arc<Self>, closed: drakeflake_pulls::Closed, login: pulls::LoginUse) {
        pulls::check(self, closed, login);
    }

    pub fn add_pull(
        self: &Arc<Self>,
        reference: drakeflake_pulls::PullReference,
        input: String,
        login: pulls::LoginUse,
    ) -> CancelToken {
        pulls::add(self, reference, input, login)
    }

    pub fn remove_pull(self: &Arc<Self>, repo: drakeflake_pulls::Repo, number: u32) {
        pulls::remove(self, repo, number);
    }

    pub fn clear_done_pulls(self: &Arc<Self>) {
        pulls::clear_done(self);
    }

    pub fn suggest_packages(self: &Arc<Self>, number: u32, title: String, login: pulls::LoginUse) {
        pins::suggest(self, number, title, login);
    }

    pub fn look_up_pinned(self: &Arc<Self>, attr: PackageAttr, from: Origin) -> CancelToken {
        pins::look_up(self, attr, from)
    }

    pub fn check_pins(self: &Arc<Self>) -> CancelToken {
        pins::check(self)
    }

    pub fn update_pin(self: &Arc<Self>, origin: Origin) -> CancelToken {
        pins::update(self, origin)
    }

    pub fn look_at_hardware(self: &Arc<Self>) {
        pins::look_at_hardware(self);
    }

    pub fn find_modules(self: &Arc<Self>, machine: drakeflake_pins::Machine) -> CancelToken {
        pins::find_modules(self, machine)
    }

    pub fn load_secret_files(self: &Arc<Self>) {
        secrets::load_files(self);
    }

    pub fn load_declared_secrets(self: &Arc<Self>) {
        secrets::load_declared(self);
    }

    pub fn run_sops(self: &Arc<Self>, action: secrets::SopsAction, files: Vec<PathBuf>) {
        secrets::run(self, action, files);
    }

    pub fn create_secret_file(self: &Arc<Self>, name: &str) -> Result<(), secrets::SecretsError> {
        secrets::create(self, name)
    }

    /// The folder of the generated file below the flake. `None` for a file outside of it.
    pub fn entry_folder(&self) -> Option<PathBuf> {
        secrets::entry_folder(self)
    }

    pub fn track_secret_file(self: &Arc<Self>, file: PathBuf) {
        secrets::add_to_git(self, file);
    }

    pub fn load_customise(
        self: &Arc<Self>,
        number: CustomiseNumber,
        attr: PackageAttr,
    ) -> CancelToken {
        customise::load(self, number, attr)
    }

    pub fn check_customised(
        self: &Arc<Self>,
        number: CustomiseNumber,
        attr: PackageAttr,
        custom: Customisation,
    ) -> CancelToken {
        customise::check(self, number, attr, custom)
    }

    pub fn fetch_patch(
        self: &Arc<Self>,
        number: CustomiseNumber,
        origin: customise::PatchOrigin,
    ) -> CancelToken {
        customise::fetch_patch(self, number, origin)
    }

    pub fn test_customised(
        self: &Arc<Self>,
        attr: PackageAttr,
        custom: Customisation,
    ) -> Result<(), HubError> {
        customise::test_build(self, attr, custom)
    }

    pub fn look_for_vanished(self: &Arc<Self>, state: &ManagedState) {
        customise::look_for_vanished(self, state);
    }
}
