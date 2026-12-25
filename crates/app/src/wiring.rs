use core::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use qtbridge::{QApp, QmlMethodInvoker, QmlObject};

use crate::hub::Hub;
use crate::models::catalog::CatalogModel;
use crate::models::changes::ChangeModel;
use crate::models::checkup::CheckupModel;
use crate::models::config::{SaveTo, SavedConfig};
use crate::models::console::ConsoleModel;
use crate::models::customise::CustomiseModel;
use crate::models::docs::DocsModel;
use crate::models::fleet::FleetModel;
use crate::models::functions::FunctionModel;
use crate::models::generations::GenerationsModel;
use crate::models::images::ImagesModel;
use crate::models::inputs::InputsModel;
use crate::models::installed::InstalledModel;
use crate::models::options::{OptionModel, View};
use crate::models::ownfiles::OwnFilesModel;
use crate::models::packages::PackageModel;
use crate::models::persistence::PersistenceModel;
use crate::models::pins::PinsModel;
use crate::models::pulls::PullsModel;
use crate::models::relay::{OpenNote, Relay};
use crate::models::search::SearchModel;
use crate::models::secrets::SecretsModel;
use crate::models::settings::SettingsModel;
use crate::models::setup::SetupModel;
use crate::models::system::SystemModel;
use crate::models::targets::TargetsModel;
use crate::models::upgrade::UpgradeModel;
use crate::models::vulnerabilities::VulnerabilityModel;
use crate::startup::{Launch, Startup};

pub struct Models {
    options: Rc<RefCell<OptionModel>>,
    configured: Rc<RefCell<OptionModel>>,
    home: Rc<RefCell<OptionModel>>,
    tree: Rc<RefCell<OptionModel>>,
    home_tree: Rc<RefCell<OptionModel>>,
    packages: Rc<RefCell<PackageModel>>,
    changes: Rc<RefCell<ChangeModel>>,
    system: Rc<RefCell<SystemModel>>,
    console: Rc<RefCell<ConsoleModel>>,
    setup: Rc<RefCell<SetupModel>>,
    inputs: Rc<RefCell<InputsModel>>,
    images: Rc<RefCell<ImagesModel>>,
    generations: Rc<RefCell<GenerationsModel>>,
    settings: Rc<RefCell<SettingsModel>>,
    functions: Rc<RefCell<FunctionModel>>,
    search: Rc<RefCell<SearchModel>>,
    docs: Rc<RefCell<DocsModel>>,
    persistence: Rc<RefCell<PersistenceModel>>,
    fleet: Rc<RefCell<FleetModel>>,
    pulls: Rc<RefCell<PullsModel>>,
    installed: Rc<RefCell<InstalledModel>>,
    vulnerabilities: Rc<RefCell<VulnerabilityModel>>,
    upgrade: Rc<RefCell<UpgradeModel>>,
    secrets: Rc<RefCell<SecretsModel>>,
    targets: Rc<RefCell<TargetsModel>>,
    checkup: Rc<RefCell<CheckupModel>>,
    own_files: Rc<RefCell<OwnFilesModel>>,
    catalog: Rc<RefCell<CatalogModel>>,
    pins: Rc<RefCell<PinsModel>>,
    customise: Rc<RefCell<CustomiseModel>>,
}

impl Models {
    pub fn new(hub: &Arc<Hub>, relay: &Arc<Relay>, startup: Startup) -> Self {
        let launch = startup.launch();

        if let Some(request) = startup.opens() {
            relay.open.post(OpenNote::AtStart(request));
        }

        let (config, overrides) = startup.into_parts();
        let flake = overrides.apply(&config.targets.active().nix).flake_path;
        let config = Rc::new(SavedConfig::new(
            Arc::clone(hub),
            config,
            overrides,
            SaveTo::UserConfig,
        ));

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
            persistence: shared(PersistenceModel::new(Arc::clone(hub))),
            fleet: shared(FleetModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                Rc::clone(&config),
            )),
            installed: shared(InstalledModel::new(Arc::clone(hub))),
            vulnerabilities: shared(VulnerabilityModel::new(Arc::clone(hub))),
            upgrade: shared(UpgradeModel::new(Arc::clone(hub))),
            secrets: shared(SecretsModel::new(Arc::clone(hub))),
            checkup: shared(CheckupModel::new(Arc::clone(hub))),
            own_files: shared(OwnFilesModel::new(Arc::clone(hub))),
            catalog: shared(CatalogModel::new(Arc::clone(hub))),
            pins: shared(PinsModel::new(Arc::clone(hub))),
            customise: shared(CustomiseModel::new(Arc::clone(hub))),
            pulls: shared(PullsModel::new(Arc::clone(hub), Rc::clone(&config))),
            targets: shared(TargetsModel::new(
                Arc::clone(hub),
                Arc::clone(relay),
                config,
            )),
        }
    }

    pub fn expose(&self, app: &mut QApp) {
        app.set_initial_object("optionModel", Rc::clone(&self.options))
            .set_initial_object("configuredModel", Rc::clone(&self.configured))
            .set_initial_object("homeModel", Rc::clone(&self.home))
            .set_initial_object("treeModel", Rc::clone(&self.tree))
            .set_initial_object("homeTreeModel", Rc::clone(&self.home_tree))
            .set_initial_object("packageModel", Rc::clone(&self.packages))
            .set_initial_object("changeModel", Rc::clone(&self.changes))
            .set_initial_object("systemModel", Rc::clone(&self.system))
            .set_initial_object("consoleModel", Rc::clone(&self.console))
            .set_initial_object("setupModel", Rc::clone(&self.setup))
            .set_initial_object("inputsModel", Rc::clone(&self.inputs))
            .set_initial_object("imagesModel", Rc::clone(&self.images))
            .set_initial_object("generationsModel", Rc::clone(&self.generations))
            .set_initial_object("settingsModel", Rc::clone(&self.settings))
            .set_initial_object("functionModel", Rc::clone(&self.functions))
            .set_initial_object("searchModel", Rc::clone(&self.search))
            .set_initial_object("docsModel", Rc::clone(&self.docs))
            .set_initial_object("persistenceModel", Rc::clone(&self.persistence))
            .set_initial_object("fleetModel", Rc::clone(&self.fleet))
            .set_initial_object("pullsModel", Rc::clone(&self.pulls))
            .set_initial_object("installedModel", Rc::clone(&self.installed))
            .set_initial_object("vulnerabilityModel", Rc::clone(&self.vulnerabilities))
            .set_initial_object("upgradeModel", Rc::clone(&self.upgrade))
            .set_initial_object("secretsModel", Rc::clone(&self.secrets))
            .set_initial_object("targetsModel", Rc::clone(&self.targets))
            .set_initial_object("checkupModel", Rc::clone(&self.checkup))
            .set_initial_object("ownFilesModel", Rc::clone(&self.own_files))
            .set_initial_object("catalogModel", Rc::clone(&self.catalog))
            .set_initial_object("pinsModel", Rc::clone(&self.pins))
            .set_initial_object("customiseModel", Rc::clone(&self.customise));
    }

    pub fn attach(&self, hub: &Hub, relay: &Relay, launch: Launch) {
        let mail = hub.mail();
        let mut busy = 0_u32;
        let mut connect = |invoker: Option<QmlMethodInvoker>, attach: &dyn Fn(QmlMethodInvoker)| {
            invoker.map_or_else(|| busy += 1_u32, attach);
        };

        connect(invoker(&self.options), &|it| mail.options.attach(it));
        connect(invoker(&self.configured), &|it| mail.configured.attach(it));
        connect(invoker(&self.home), &|it| mail.home.attach(it));
        connect(invoker(&self.tree), &|it| mail.tree.attach(it));
        connect(invoker(&self.home_tree), &|it| mail.home_tree.attach(it));
        connect(invoker(&self.packages), &|it| mail.packages.attach(it));
        connect(invoker(&self.changes), &|it| mail.changes.attach(it));
        connect(invoker(&self.system), &|it| mail.system.attach(it));
        connect(invoker(&self.system), &|it| relay.system.attach(it));
        connect(invoker(&self.console), &|it| mail.console.attach(it));
        connect(invoker(&self.setup), &|it| mail.setup.attach(it));
        connect(invoker(&self.inputs), &|it| mail.inputs.attach(it));
        connect(invoker(&self.images), &|it| mail.images.attach(it));
        connect(invoker(&self.generations), &|it| {
            mail.generations.attach(it);
        });
        connect(invoker(&self.functions), &|it| mail.functions.attach(it));
        connect(invoker(&self.search), &|it| mail.search.attach(it));
        connect(invoker(&self.persistence), &|it| {
            mail.persistence.attach(it);
        });
        connect(invoker(&self.settings), &|it| mail.settings.attach(it));
        connect(invoker(&self.fleet), &|it| mail.fleet.attach(it));
        connect(invoker(&self.installed), &|it| mail.installed.attach(it));
        connect(invoker(&self.vulnerabilities), &|it| {
            mail.vulnerabilities.attach(it);
        });
        connect(invoker(&self.upgrade), &|it| mail.upgrade.attach(it));
        connect(invoker(&self.secrets), &|it| mail.secrets.attach(it));
        connect(invoker(&self.pulls), &|it| mail.pulls.attach(it));
        connect(invoker(&self.targets), &|it| mail.targets.attach(it));
        connect(invoker(&self.checkup), &|it| mail.checkup.attach(it));
        connect(invoker(&self.own_files), &|it| mail.own_files.attach(it));
        connect(invoker(&self.catalog), &|it| mail.catalog.attach(it));
        connect(invoker(&self.pins), &|it| mail.pins.attach(it));
        connect(invoker(&self.customise), &|it| mail.customise.attach(it));
        connect(invoker(&self.targets), &|it| relay.open.attach(it));

        match launch {
            // Queued: runs once the event loop is up, independent of QML.
            Launch::Load => connect(invoker(&self.system), &|it| {
                it.invoke_method("start");
            }),
            Launch::Setup => {
                log::info!("first start without a usable flake: showing the setup assistant");
            }
        }

        if busy > 0_u32 {
            log::warn!("{busy} models were busy and not connected to the hub");
        }
    }
}

fn shared<T>(model: T) -> Rc<RefCell<T>> {
    Rc::new(RefCell::new(model))
}

fn invoker<T>(model: &RefCell<T>) -> Option<QmlMethodInvoker>
where
    T: QmlObject,
{
    model
        .try_borrow()
        .ok()
        .map(|model| model.get_qml_method_invoker())
}
