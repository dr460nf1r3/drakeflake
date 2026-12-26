use super::dependencies::DependenciesMsg;
use super::explain::ExplainMsg;
use super::fleet::Reload;
use super::{
    ChangesMsg, ConsoleMsg, FunctionsMsg, GenerationsMsg, ImagesMsg, InputsMsg, InstalledMsg,
    Mailbox, OptionsMsg, PackagesMsg, PullsMsg, SearchMsg, SecretsMsg, SettingsMsg, SetupMsg,
    Staged, SystemMsg, TargetsChanged, UpgradeMsg, VulnerabilitiesMsg, catalog, checkup, customise,
    devshells, fleet, hardware, ownfiles, persistence, pins, recipes, rescue, units,
};

/// One line per mailbox. What a load takes away from its model is decided in `announce_load`.
macro_rules! mailboxes {
    ($($name:ident: $message:ty,)*) => {
        #[derive(Default)]
        pub struct Mailboxes {
            $(pub $name: Mailbox<$message>,)*
        }

        /// Counts the busy models of each mailbox. Without a model for every mailbox it does not
        /// compile, and the error names the mailbox.
        pub struct BusyModels {
            $(pub $name: usize,)*
        }

        impl BusyModels {
            pub const fn count(&self) -> usize {
                0 $(+ self.$name)*
            }
        }

        impl Mailboxes {
            pub fn detach_all(&self) {
                $(self.$name.detach();)*
            }
        }
    };
}

mailboxes! {
    options: OptionsMsg,
    configured: OptionsMsg,
    home: OptionsMsg,
    tree: OptionsMsg,
    home_tree: OptionsMsg,
    packages: PackagesMsg,
    changes: ChangesMsg,
    system: SystemMsg,
    console: ConsoleMsg,
    generations: GenerationsMsg,
    images: ImagesMsg,
    inputs: InputsMsg,
    setup: SetupMsg,
    functions: FunctionsMsg,
    search: SearchMsg,
    persistence: persistence::PersistenceMsg,
    settings: SettingsMsg,
    fleet: fleet::FleetMsg,
    pulls: PullsMsg,
    installed: InstalledMsg,
    dependencies: DependenciesMsg,
    vulnerabilities: VulnerabilitiesMsg,
    upgrade: UpgradeMsg,
    secrets: SecretsMsg,
    targets: TargetsChanged,
    checkup: checkup::CheckupMsg,
    own_files: ownfiles::OwnFilesMsg,
    catalog: catalog::CatalogMsg,
    pins: pins::PinsMsg,
    customise: customise::CustomiseMsg,
    rescue: rescue::RescueMsg,
    dev_shells: devshells::DevShellsMsg,
    recipes: recipes::RecipesMsg,
    units: units::UnitsMsg,
    hardware: hardware::HardwareMsg,
}

impl Mailboxes {
    pub fn post_options(&self, message: OptionsMsg) {
        if let Some(message) = recipes::RecipesMsg::of_options(&message) {
            self.recipes.post(message);
        }

        self.configured.post(message.clone());
        self.tree.post(message.clone());
        self.options.post(message);
    }

    pub fn post_home(&self, message: OptionsMsg) {
        if let Some(message) = recipes::RecipesMsg::of_home(&message) {
            self.recipes.post(message);
        }

        self.home_tree.post(message.clone());
        self.home.post(message);
    }

    pub fn post_packages(&self, message: PackagesMsg) {
        if let Some(message) = recipes::RecipesMsg::of_packages(&message) {
            self.recipes.post(message);
        }

        self.packages.post(message);
    }

    /// Tells every model what a load takes away. No `..` in the pattern, so a new mailbox does not
    /// compile until it gets a reset or is named as one that holds nothing of a target.
    #[expect(
        clippy::too_many_lines,
        reason = "one line for each mailbox, and the pattern has to name them all"
    )]
    pub fn announce_load(&self, reload: Reload) {
        let Self {
            options: _,
            configured: _,
            home: _,
            tree: _,
            home_tree: _,
            packages,
            changes,
            system: _,
            console,
            generations,
            images,
            // `SystemModel` tells it the flake, which it shows before a load ends.
            inputs: _,
            setup,
            functions: _,
            search,
            persistence,
            settings: _,
            fleet,
            pulls: _,
            installed: _,
            dependencies,
            vulnerabilities,
            upgrade,
            secrets,
            targets: _,
            checkup,
            own_files,
            catalog: _,
            pins,
            customise,
            rescue,
            dev_shells,
            recipes,
            units,
            hardware,
        } = self;

        self.post_options(OptionsMsg::Reset);
        self.post_home(OptionsMsg::Reset);
        packages.post(PackagesMsg::Reset);
        fleet.post(fleet::FleetMsg::Reset(reload));
        recipes.post(recipes::RecipesMsg::Reset(reload));
        console.post(ConsoleMsg::Explain(ExplainMsg::Load(None)));

        if reload == Reload::SameFlake {
            changes.post(ChangesMsg::Reset(Staged::Keep));
            return;
        }

        console.post(ConsoleMsg::Explain(ExplainMsg::Run(None)));
        changes.post(ChangesMsg::Reset(Staged::Drop));
        generations.post(GenerationsMsg::Reset);
        images.post(ImagesMsg::Reset);
        setup.post(SetupMsg::Reset);
        search.post(SearchMsg::Reset);
        persistence.post(persistence::PersistenceMsg::Reset);
        dependencies.post(DependenciesMsg::Reset);
        vulnerabilities.post(VulnerabilitiesMsg::Reset);
        upgrade.post(UpgradeMsg::Reset);
        secrets.post(SecretsMsg::Reset);
        checkup.post(checkup::CheckupMsg::Reset);
        own_files.post(ownfiles::OwnFilesMsg::Reset);
        pins.post(pins::PinsMsg::Reset);
        customise.post(customise::CustomiseMsg::Reset);
        rescue.post(rescue::RescueMsg::Reset);
        dev_shells.post(devshells::DevShellsMsg::Reset);
        units.post(units::UnitsMsg::Reset);
        hardware.post(hardware::HardwareMsg::Reset);
    }
}
