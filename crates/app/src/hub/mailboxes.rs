use super::{
    ChangesMsg, ConsoleMsg, FunctionsMsg, GenerationsMsg, ImagesMsg, InputsMsg, InstalledMsg,
    Mailbox, OptionsMsg, PackagesMsg, PullsMsg, SearchMsg, SecretsMsg, SettingsMsg, SetupMsg,
    SystemMsg, TargetsChanged, UpgradeMsg, VulnerabilitiesMsg, catalog, checkup, customise, fleet,
    ownfiles, persistence, pins,
};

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
    pub own_files: Mailbox<ownfiles::OwnFilesMsg>,
    pub catalog: Mailbox<catalog::CatalogMsg>,
    pub pins: Mailbox<pins::PinsMsg>,
    pub customise: Mailbox<customise::CustomiseMsg>,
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
            own_files,
            catalog,
            pins,
            customise,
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
        own_files.detach();
        catalog.detach();
        pins.detach();
        customise.detach();
    }
}
