use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::CancelToken;

use crate::hub::{Hub, installed, pulls, secrets, upgrade, vulnerabilities};

impl Hub {
    pub fn load_installed(self: &Arc<Self>, known: Vec<PathBuf>) {
        installed::load(self, known);
    }

    pub fn load_vulnerabilities(self: &Arc<Self>) {
        vulnerabilities::load(self);
    }

    pub fn scan_vulnerabilities(self: &Arc<Self>) -> CancelToken {
        vulnerabilities::scan(self)
    }

    pub fn hide_vulnerability(self: &Arc<Self>, entry: drakeflake_vulnix::Hidden, hide: bool) {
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
    ) {
        pulls::add(self, reference, input, login);
    }

    pub fn remove_pull(self: &Arc<Self>, repo: drakeflake_pulls::Repo, number: u32) {
        pulls::remove(self, repo, number);
    }

    pub fn clear_done_pulls(self: &Arc<Self>) {
        pulls::clear_done(self);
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

    pub fn track_secret_file(self: &Arc<Self>, file: PathBuf) {
        secrets::add_to_git(self, file);
    }
}
