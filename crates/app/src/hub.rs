//! qtbridge aborts on a nested model borrow, so everything crossing models or threads is posted to a [`Mailbox`].

mod apply;
mod argv;
mod busy;
mod cache_root;
mod capabilities;
pub mod catalog;
pub mod checkup;
pub mod cleanup;
mod commands;
mod commit;
pub mod comparison;
mod console;
pub mod editor;
pub mod emulator;
mod error;
mod evaluation;
mod facade;
mod flake_search;
pub mod fleet;
mod functions;
pub mod generations;
pub mod gitsync;
pub mod guided;
pub mod history;
mod home;
mod host_list;
mod ids;
mod images;
mod import;
pub mod installed;
#[cfg(test)]
mod integration;
pub mod keepers;
mod listing;
mod load;
mod lock;
mod mailbox;
mod messages;
mod operations;
mod package_sets;
pub mod persistence;
pub mod pins;
pub mod portal;
mod preview;
mod programs;
mod pty;
pub mod pulls;
pub mod qml_path;
mod rebuild;
mod refresh;
mod reload;
mod review;
pub mod revisions;
mod scans;
mod secrets;
mod services;
mod session;
pub mod setup;
mod steps;
mod system;
mod target;
pub mod terminal;
#[cfg(test)]
pub mod test_support;
#[cfg(test)]
mod tests;
mod try_package;
mod upgrade;
mod values;
mod vm;
mod vulnerabilities;

use core::panic::AssertUnwindSafe;
use core::time::Duration;
use std::panic::catch_unwind;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cache_root::CacheRoot;
pub use cache_root::CacheUse;
pub use capabilities::Capabilities;
pub use commands::commands_ready;
pub use commit::CommitResult;
use console::Console;
use drakeflake_exec::{CancelToken, Context};
use drakeflake_flake::Nix;
pub use error::HubError;
use evaluation::Evaluation;
pub use flake_search::FlakeHit;
pub use ids::{ConsoleSession, HomeEpoch, LoadGeneration, PlanNumber, PreviewNumber, TreeNumber};
pub use installed::InstalledMsg;
pub use load::LoadRequest;
pub use lock::Upstream;
pub use mailbox::Mailbox;
use messages::WarningId;
pub use messages::{
    ChangesMsg, CheckRequest, CommandLookupError, ConsoleMsg, EvalError, FunctionsMsg,
    GenerationsMsg, ImagesMsg, InputsMsg, LockReadError, ManagedError, Mode, OptionsMsg,
    PackagesMsg, Question, SearchMsg, SettingsMsg, SetupMsg, Staged, SystemMsg, TargetInfo,
    TargetsChanged, Warning,
};
pub use operations::Outcome;
use operations::{Exclusive, Operations, Reporting};
pub use preview::{PreviewError, UpdatePreview};
pub use programs::NIX_STORE;
use programs::{find_program, find_root_program, helper_path, in_store};
pub use pty::Answer;
pub use pulls::{LoginUse, PullsError, PullsMsg};
pub use secrets::{PlacedSecret, SecretFile, SecretsMsg, SopsAction};
use services::Services;
use session::Session;
pub use upgrade::{Basis, NewOptions, UpgradeMsg, UpgradeReport};
pub use vulnerabilities::VulnerabilitiesMsg;

#[derive(Default)]
pub struct Mailboxes {
    pub options: Mailbox<OptionsMsg>,
    pub configured: Mailbox<OptionsMsg>,
    pub home: Mailbox<OptionsMsg>,
    pub tree: Mailbox<OptionsMsg>,
    pub home_tree: Mailbox<OptionsMsg>,
    pub packages: Mailbox<PackagesMsg>,
    pub changes: Mailbox<ChangesMsg>,
    pub system: Mailbox<SystemMsg>,
    pub console: Mailbox<ConsoleMsg>,
    pub generations: Mailbox<GenerationsMsg>,
    pub images: Mailbox<ImagesMsg>,
    pub inputs: Mailbox<InputsMsg>,
    pub setup: Mailbox<SetupMsg>,
    pub functions: Mailbox<FunctionsMsg>,
    pub search: Mailbox<SearchMsg>,
    pub persistence: Mailbox<persistence::PersistenceMsg>,
    pub settings: Mailbox<SettingsMsg>,
    pub fleet: Mailbox<fleet::FleetMsg>,
    pub pulls: Mailbox<PullsMsg>,
    pub installed: Mailbox<InstalledMsg>,
    pub vulnerabilities: Mailbox<VulnerabilitiesMsg>,
    pub upgrade: Mailbox<UpgradeMsg>,
    pub secrets: Mailbox<SecretsMsg>,
    pub targets: Mailbox<TargetsChanged>,
    pub checkup: Mailbox<checkup::CheckupMsg>,
    pub catalog: Mailbox<catalog::CatalogMsg>,
    pub pins: Mailbox<pins::PinsMsg>,
}

impl Mailboxes {
    pub fn post_options(&self, message: OptionsMsg) {
        self.configured.post(message.clone());
        self.tree.post(message.clone());
        self.options.post(message);
    }

    pub fn post_home(&self, message: OptionsMsg) {
        self.home_tree.post(message.clone());
        self.home.post(message);
    }

    /// No `..` in the pattern, so a new mailbox does not compile until it is detached here.
    pub fn detach_all(&self) {
        let Self {
            options,
            configured,
            home,
            tree,
            home_tree,
            packages,
            changes,
            system,
            console,
            generations,
            images,
            inputs,
            setup,
            functions,
            search,
            persistence,
            settings,
            fleet,
            pulls,
            installed,
            vulnerabilities,
            upgrade,
            secrets,
            targets,
            checkup,
            catalog,
            pins,
        } = self;

        options.detach();
        configured.detach();
        home.detach();
        tree.detach();
        home_tree.detach();
        packages.detach();
        changes.detach();
        system.detach();
        console.detach();
        generations.detach();
        images.detach();
        inputs.detach();
        setup.detach();
        functions.detach();
        search.detach();
        persistence.detach();
        settings.detach();
        fleet.detach();
        pulls.detach();
        installed.detach();
        vulnerabilities.detach();
        upgrade.detach();
        secrets.detach();
        targets.detach();
        checkup.detach();
        catalog.detach();
        pins.detach();
    }
}

pub struct Hub {
    mail: Arc<Mailboxes>,
    processes: Context,
    session: Session,
    operations: Operations,
    evaluation: Evaluation,
    console: Console,
    background: CancelToken,
    caches: CacheRoot,
}

impl Default for Hub {
    fn default() -> Self {
        Self::with_processes(Context::system())
    }
}

impl Hub {
    fn with_processes(processes: Context) -> Self {
        let mail = Arc::new(Mailboxes::default());

        Self {
            console: Console::new(Arc::clone(&mail)),
            mail,
            processes,
            session: Session::default(),
            operations: Operations::default(),
            evaluation: Evaluation::default(),
            background: CancelToken::new(),
            caches: Self::cache_root(),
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

    /// As [`Self::spawn_background`], with a token that cancels this job alone.
    pub fn spawn_cancellable(
        self: &Arc<Self>,
        name: &str,
        job: impl FnOnce(&Arc<Self>, &Nix) + Send + 'static,
    ) -> CancelToken {
        let token = self.session.scoped_token();
        let nix = self.nix_with(token.clone());
        launch(self, name, move |hub| job(hub, &nix));
        token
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
        name: &'static str,
        reporting: Reporting,
        job: impl FnOnce(&Exclusive) -> Outcome + Send + 'static,
    ) -> Result<(), HubError> {
        operations::start(self, name, reporting, job)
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

fn launch(hub: &Arc<Hub>, name: &str, job: impl FnOnce(&Arc<Hub>) + Send + 'static) {
    let owner = Arc::clone(hub);
    let label = name.to_owned();

    let spawned = std::thread::Builder::new()
        .name(format!("df-{name}"))
        .spawn(move || {
            let outcome = catch_unwind(AssertUnwindSafe(|| job(&owner)));

            if outcome.is_err() {
                let log = crate::crash::crash_log_path()
                    .map_or_else(|| "the log".to_owned(), |path| path.display().to_string());

                owner.log_error(format!(
                    "Internal error in background task \"{label}\". See {log}"
                ));
            }
        });

    match spawned {
        Ok(_) => log::trace!("started background task {name}"),
        Err(err) => hub.log_error(format!("Cannot start background task \"{name}\": {err}")),
    }
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
