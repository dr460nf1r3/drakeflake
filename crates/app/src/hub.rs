//! qtbridge aborts on a nested model borrow, so everything crossing models or threads is posted to a [`Mailbox`].

pub mod apply;
mod argv;
mod ask;
mod busy;
mod cache_root;
pub mod caches;
mod capabilities;
pub mod catalog;
pub mod changeset;
pub mod checkup;
pub mod cleanup;
pub mod commands;
mod commit;
pub mod comparison;
mod console;
pub mod customise;
pub mod dependencies;
pub mod devshells;
pub mod editor;
pub mod emulator;
pub mod entries;
mod error;
mod evaluation;
pub mod explain;
mod facade;
pub mod flake_search;
pub mod fleet;
pub mod functions;
pub mod generations;
pub mod gitsync;
pub mod guided;
pub mod hardware;
pub mod history;
pub mod home;
mod home_place;
mod host_list;
mod ids;
pub mod images;
pub mod impact;
mod import;
pub mod installed;
#[cfg(test)]
mod integration;
mod job;
pub mod keepers;
mod launch;
mod listing;
pub mod load;
pub mod lock;
mod mailbox;
mod mailboxes;
mod messages;
mod operations;
mod other_host;
pub mod ownfiles;
pub mod package_policy;
pub mod package_sets;
mod password;
pub mod persistence;
pub mod pins;
pub mod portal;
pub mod preview;
mod programs;
mod pty;
pub mod pulls;
pub mod qml_path;
pub mod rebuild;
pub mod recipes;
mod refresh;
mod reload;
pub mod rescue;
pub mod review;
pub mod revisions;
pub mod scans;
pub mod secrets;
mod services;
mod session;
pub mod setup;
mod state_file;
mod steps;
pub mod system;
pub mod target;
pub mod terminal;
#[cfg(test)]
pub mod test_support;
#[cfg(test)]
mod tests;
pub mod try_package;
mod unapplied;
pub mod units;
pub mod upgrade;
mod values;
pub mod vm;
pub mod vulnerabilities;

use core::time::Duration;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub use ask::{Reply, Request, Ticket, Unanswered};
use cache_root::CacheRoot;
pub use capabilities::Capabilities;
pub use commit::CommitResult;
use commit::PendingFiles;
use console::Console;
pub use dependencies::DependenciesMsg;
pub use drakeflake_evaluate::CacheUse;
use drakeflake_exec::{CancelToken, Context};
use drakeflake_flake::Nix;
pub use error::HubError;
use evaluation::Evaluation;
pub use flake_search::FlakeHit;
pub use home_place::HomePlace;
pub use ids::{ConsoleSession, HomeEpoch, LoadGeneration, TreeNumber};
pub use installed::InstalledMsg;
use launch::launch;
pub use load::LoadRequest;
pub use lock::Upstream;
pub use mailbox::Mailbox;
pub use mailboxes::{BusyModels, Mailboxes};
pub use messages::{
    ChangesMsg, CheckRequest, CommandLookupError, ConsoleMsg, EvalError, FunctionsMsg,
    GenerationsMsg, ImagesMsg, InputsMsg, LockReadError, ManagedError, Mode, OptionsMsg,
    PackagesMsg, Question, SearchMsg, SettingsMsg, SetupMsg, Staged, Stop, SystemMsg, TargetInfo,
    TargetsChanged, Warning, WarningId,
};
use operations::{Exclusive, Operations};
pub use operations::{Operation, Outcome};
pub use preview::{PreviewError, UpdatePreview};
pub use programs::NIX_STORE;
use programs::{find_program, find_root_program, helper_path, in_store};
pub use pty::Answer;
pub use pulls::{LoginUse, PullsError, PullsMsg};
pub use secrets::{Declared, PlacedScope, PlacedSecret, SecretFile, SecretsMsg, SopsAction};
use services::Services;
use session::Session;
pub use system::HomeConflict;
pub use unapplied::Unapplied;
pub use upgrade::{Basis, NewOptions, UpgradeMsg, UpgradeReport};
pub use vulnerabilities::VulnerabilitiesMsg;

pub struct Hub {
    mail: Arc<Mailboxes>,
    processes: Context,
    session: Session,
    operations: Operations,
    evaluation: Evaluation,
    console: Console,
    background: CancelToken,
    caches: CacheRoot,
    pending_files: PendingFiles,
}

impl Default for Hub {
    fn default() -> Self {
        Self::with_processes(Context::system())
    }
}

impl Hub {
    fn with_processes(processes: Context) -> Self {
        let mail = Arc::new(Mailboxes::default());
        let caches = Self::cache_root();

        Self {
            console: Console::new(Arc::clone(&mail)),
            mail,
            processes,
            session: Session::default(),
            operations: Operations::default(),
            evaluation: Evaluation::default(),
            background: CancelToken::new(),
            pending_files: PendingFiles::for_hub(&caches),
            caches,
        }
    }

    #[cfg(test)]
    pub fn with_context(exec: Context) -> Self {
        Self::with_processes(exec)
    }

    #[must_use = "the mailboxes are only looked up, nothing is posted"]
    pub fn mail(&self) -> &Mailboxes {
        &self.mail
    }

    const fn session(&self) -> &Session {
        &self.session
    }

    const fn operations(&self) -> &Operations {
        &self.operations
    }

    const fn evaluation(&self) -> &Evaluation {
        &self.evaluation
    }

    #[cfg(not(test))]
    fn cache_root() -> CacheRoot {
        CacheRoot::user()
    }

    #[cfg(test)]
    fn cache_root() -> CacheRoot {
        CacheRoot::temporary()
    }

    const fn caches(&self) -> &CacheRoot {
        &self.caches
    }

    const fn console(&self) -> &Console {
        &self.console
    }

    const fn pending_files(&self) -> &PendingFiles {
        &self.pending_files
    }

    fn services(&self) -> Services<'_> {
        Services {
            session: &self.session,
            console: &self.console,
            mail: &self.mail,
            caches: &self.caches,
        }
    }

    #[cfg(test)]
    #[must_use = "the context is only built"]
    pub fn nix(&self) -> Nix {
        self.nix_with(CancelToken::new())
    }

    fn nix_with(&self, cancel: CancelToken) -> Nix {
        Nix::new(self.processes.with_cancel(cancel))
    }

    pub fn spawn_background(
        self: &Arc<Self>,
        name: &str,
        job: impl FnOnce(&Arc<Self>, &Nix) + Send + 'static,
    ) {
        let nix = self.nix_with(self.session.scoped_token());
        launch(self, name, move |hub| job(hub, &nix));
    }

    fn spawn_persistent(
        self: &Arc<Self>,
        name: &str,
        job: impl FnOnce(&Arc<Self>, &Nix) + Send + 'static,
    ) -> CancelToken {
        let token = self.background.child();
        let nix = self.nix_with(token.clone());
        launch(self, name, move |hub| job(hub, &nix));
        token
    }

    fn spawn_exclusive(
        self: &Arc<Self>,
        operation: Operation,
        job: impl FnOnce(&Exclusive) -> Outcome + Send + 'static,
    ) -> Result<(), HubError> {
        operations::start(self, operation, job)
    }

    /// Called after the event loop ended: no thread may call into Qt anymore.
    pub fn shutdown(&self) {
        self.operations.cancel();
        self.session.cancel_load();
        self.background.cancel();
        self.mail.detach_all();
    }

    pub fn watch_ui(self: &Arc<Self>, after: Duration) {
        self.spawn_persistent("ui-watchdog", move |hub, _| {
            std::thread::sleep(after);
            hub.mail.system.post(SystemMsg::CheckUi);
        });
    }
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
