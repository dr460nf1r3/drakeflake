use core::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use qtbridge::{QApp, QThreadHandle, QmlObject};

use crate::hub::{BusyModels, Hub, Mailbox, Mailboxes};
use crate::models::catalog::CatalogModel;
use crate::models::changes::ChangeModel;
use crate::models::checkup::CheckupModel;
use crate::models::config::{SaveTo, SavedConfig};
use crate::models::console::ConsoleModel;
use crate::models::customise::CustomiseModel;
use crate::models::dependencies::DependenciesModel;
use crate::models::devshells::DevShellsModel;
use crate::models::docs::DocsModel;
use crate::models::fleet::FleetModel;
use crate::models::functions::FunctionModel;
use crate::models::generations::GenerationsModel;
use crate::models::hardware::HardwareModel;
use crate::models::images::ImagesModel;
use crate::models::inputs::InputsModel;
use crate::models::installed::InstalledModel;
use crate::models::options::{OptionModel, View};
use crate::models::ownfiles::OwnFilesModel;
use crate::models::packages::PackageModel;
use crate::models::persistence::PersistenceModel;
use crate::models::pins::PinsModel;
use crate::models::pulls::PullsModel;
use crate::models::recipes::RecipesModel;
use crate::models::relay::{OpenNote, Relay};
use crate::models::rescue::RescueModel;
use crate::models::search::SearchModel;
use crate::models::secrets::SecretsModel;
use crate::models::settings::SettingsModel;
use crate::models::setup::SetupModel;
use crate::models::system::SystemModel;
use crate::models::targets::TargetsModel;
use crate::models::tour::TourModel;
use crate::models::units::UnitsModel;
use crate::models::upgrade::UpgradeModel;
use crate::models::vulnerabilities::VulnerabilityModel;
use crate::startup::{Launch, Startup};

/// One line per model: its field, its type and its name in `Main.qml`. The field also names its
/// mailbox, so a mailbox without a model does not compile, nor does a model without one.
macro_rules! models {
    (
        with_mailbox { $($name:ident: $model:ty = $qml:literal,)* }
        without_mailbox { $($silent:ident: $silent_model:ty = $silent_qml:literal,)* }
    ) => {
        pub struct Models {
            $($name: Rc<RefCell<$model>>,)*
            $($silent: Rc<RefCell<$silent_model>>,)*
        }

        impl Models {
            #[cfg(test)]
            const QML_NAMES: &[&str] = &[$($qml,)* $($silent_qml,)*];

            pub fn expose(&self, app: &mut QApp) {
                $(app.set_initial_object($qml, Rc::clone(&self.$name));)*
                $(app.set_initial_object($silent_qml, Rc::clone(&self.$silent));)*
            }

            fn attach_mailboxes(&self, mail: &Mailboxes) -> usize {
                BusyModels {
                    $($name: connect(&self.$name, &mail.$name, <$model>::drain),)*
                }
                .count()
            }
        }
    };
}

models! {
    with_mailbox {
        options: OptionModel = "optionModel",
        configured: OptionModel = "configuredModel",
        home: OptionModel = "homeModel",
        tree: OptionModel = "treeModel",
        home_tree: OptionModel = "homeTreeModel",
        packages: PackageModel = "packageModel",
        changes: ChangeModel = "changeModel",
        system: SystemModel = "systemModel",
        console: ConsoleModel = "consoleModel",
        setup: SetupModel = "setupModel",
        inputs: InputsModel = "inputsModel",
        images: ImagesModel = "imagesModel",
        generations: GenerationsModel = "generationsModel",
        functions: FunctionModel = "functionModel",
        search: SearchModel = "searchModel",
        persistence: PersistenceModel = "persistenceModel",
        settings: SettingsModel = "settingsModel",
        fleet: FleetModel = "fleetModel",
        installed: InstalledModel = "installedModel",
        dependencies: DependenciesModel = "dependenciesModel",
        vulnerabilities: VulnerabilityModel = "vulnerabilityModel",
        upgrade: UpgradeModel = "upgradeModel",
        secrets: SecretsModel = "secretsModel",
        pulls: PullsModel = "pullsModel",
        targets: TargetsModel = "targetsModel",
        checkup: CheckupModel = "checkupModel",
        own_files: OwnFilesModel = "ownFilesModel",
        catalog: CatalogModel = "catalogModel",
        pins: PinsModel = "pinsModel",
        customise: CustomiseModel = "customiseModel",
        rescue: RescueModel = "rescueModel",
        dev_shells: DevShellsModel = "devShellsModel",
        recipes: RecipesModel = "recipesModel",
        units: UnitsModel = "unitsModel",
        hardware: HardwareModel = "hardwareModel",
    }
    without_mailbox {
        docs: DocsModel = "docsModel",
        tour: TourModel = "tourModel",
    }
}

impl Models {
    pub fn new(hub: &Arc<Hub>, relay: &Arc<Relay>, startup: Startup) -> Self {
        let launch = startup.launch();

        if let Some(request) = startup.opens() {
            relay.open.post(OpenNote::AtStart(request));
        }

        let (config, flake) = saved_config(hub, startup);

        Self {
            options: shared(OptionModel::with_view(Arc::clone(hub), View::Search)),
            configured: shared(OptionModel::with_view(Arc::clone(hub), View::Configured)),
            home: shared(OptionModel::with_view(Arc::clone(hub), View::Home)),
            tree: shared(OptionModel::with_view(Arc::clone(hub), View::Tree)),
            home_tree: shared(OptionModel::with_view(Arc::clone(hub), View::HomeTree)),
            packages: shared(PackageModel::new(Arc::clone(hub))),
            changes: shared(ChangeModel::new(Arc::clone(hub))),
            system: shared(SystemModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                Rc::clone(&config),
            )),
            console: shared(ConsoleModel::new(Arc::clone(hub))),
            setup: shared(SetupModel::new(Arc::clone(hub), launch)),
            inputs: shared(InputsModel::new(Arc::clone(hub), Arc::clone(relay), flake)),
            images: shared(ImagesModel::new(Arc::clone(hub))),
            generations: shared(GenerationsModel::new(Arc::clone(hub), Arc::clone(relay))),
            settings: shared(SettingsModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                Rc::clone(&config),
            )),
            functions: shared(FunctionModel::new(Arc::clone(hub))),
            search: shared(SearchModel::new(Arc::clone(hub))),
            docs: shared(DocsModel::new()),
            tour: shared(TourModel::new()),
            persistence: shared(PersistenceModel::new(Arc::clone(hub))),
            fleet: shared(FleetModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                Rc::clone(&config),
            )),
            installed: shared(InstalledModel::new(Arc::clone(hub))),
            dependencies: shared(DependenciesModel::new(Arc::clone(hub))),
            vulnerabilities: shared(VulnerabilityModel::new(Arc::clone(hub))),
            upgrade: shared(UpgradeModel::new(Arc::clone(hub))),
            secrets: shared(SecretsModel::new(Arc::clone(hub))),
            checkup: shared(CheckupModel::new(Arc::clone(hub))),
            own_files: shared(OwnFilesModel::new(Arc::clone(hub))),
            catalog: shared(CatalogModel::new(Arc::clone(hub))),
            pins: shared(PinsModel::new(Arc::clone(hub))),
            customise: shared(CustomiseModel::new(Arc::clone(hub))),
            rescue: shared(RescueModel::new(Arc::clone(hub), Arc::clone(relay))),
            dev_shells: shared(DevShellsModel::new(Arc::clone(hub), Rc::clone(&config))),
            recipes: shared(RecipesModel::new(Arc::clone(hub))),
            units: shared(UnitsModel::new(Arc::clone(hub))),
            hardware: shared(HardwareModel::new(Arc::clone(hub))),
            pulls: shared(PullsModel::new(Arc::clone(hub), Rc::clone(&config))),
            targets: shared(TargetsModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                config,
            )),
        }
    }

    pub fn attach(&self, hub: &Hub, relay: &Relay, launch: Launch) {
        let mut busy = self.attach_mailboxes(hub.mail())
            + connect(&self.system, &relay.system, SystemModel::drain)
            + connect(&self.targets, &relay.open, TargetsModel::drain);

        match launch {
            // Queued: runs once the event loop is up, independent of QML.
            Launch::Load => match handle(&self.system) {
                Some(system) => system.invoke(SystemModel::start),
                None => busy += 1,
            },
            Launch::Setup => {
                log::info!("first start without a usable flake: showing the setup assistant");
            }
        }

        if busy > 0 {
            log::warn!("{busy} models were busy and not connected to the hub");
        }
    }

    pub fn check_ui(&self) {
        self.system.borrow().check_ui();
    }
}

fn shared<T>(model: T) -> Rc<RefCell<T>> {
    Rc::new(RefCell::new(model))
}

fn saved_config(hub: &Arc<Hub>, startup: Startup) -> (Rc<SavedConfig>, String) {
    let (config, overrides) = startup.into_parts();
    let flake = overrides.apply(&config.targets.active().nix).flake_path;
    let config = SavedConfig::new(Arc::clone(hub), config, overrides, SaveTo::UserConfig);

    (Rc::new(config), flake)
}

/// Returns how many models were busy and get no messages.
fn connect<T, M>(model: &RefCell<T>, mailbox: &Mailbox<M>, drain: fn(&mut T)) -> usize
where
    T: QmlObject,
{
    handle(model).map_or(1, |model| {
        mailbox.attach(Box::new(move || model.invoke_mut(drain)));
        0
    })
}

fn handle<T>(model: &RefCell<T>) -> Option<QThreadHandle<T>>
where
    T: QmlObject,
{
    model
        .try_borrow()
        .ok()
        .map(|model| model.get_thread_handle())
}

#[cfg(test)]
mod tests;
